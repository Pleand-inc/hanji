use std::collections::TryReserveError;
use std::mem;

use super::arranging::{Arrangement, Standing, cursor_of};
use super::{Failure, Place, Row, SavedCursor, ScreenInUse, Size, Span, Terminal, every_row_of};
use crate::cursor::{Cursor, Stand};
use crate::grid::Grid;
use crate::history::LastRows;

#[derive(Clone, Copy, Debug)]
struct Shift {
    rows_that_leave: usize,
    rows_that_come_back: usize,
    size: Size,
}

impl Shift {
    fn row_after(self, standing: Standing) -> Option<usize> {
        (standing.row + self.rows_that_come_back).checked_sub(self.rows_that_leave)
    }

    fn place_of_the_saved(self, standing: Standing) -> Cursor {
        if self.row_after(standing).is_some() {
            self.place_of(standing)
        } else {
            Cursor::default()
        }
    }

    fn place_of(self, standing: Standing) -> Cursor {
        let last_row = usize::from(self.size.last_row());
        let row = self.row_after(standing);
        let is_on_the_screen = row.is_some_and(|row| row <= last_row);
        Cursor {
            place: Place {
                row: u16::try_from(row.unwrap_or(0).min(last_row)).unwrap_or(0),
                column: standing.column,
            },
            stand: if is_on_the_screen {
                standing.stand
            } else {
                Stand::BeforeTheNextCharacter
            },
            came_into_the_row_by_the_wrap: is_on_the_screen
                && standing.came_into_the_row_by_the_wrap,
        }
    }

    fn note_the_prompt(self, grid: &mut Grid, arrangement: &Arrangement) {
        let above = self.rows_that_leave + arrangement.rows_of_the_prompt_above;
        let Some(row) = arrangement
            .row_of_the_prompt
            .map(|row| row + self.rows_that_come_back)
        else {
            return;
        };
        grid.note_the_prompt(
            u16::try_from(row.saturating_sub(above))
                .ok()
                .filter(|row| *row < self.size.rows),
        );
        grid.note_the_rows_of_the_prompt_above(
            u32::try_from(above.saturating_sub(row)).unwrap_or(u32::MAX),
        );
    }
}

#[derive(Debug)]
struct NewMainScreen {
    grid: Grid,
    rows_taken_from_the_history: usize,
    rows_for_the_history: Vec<Row>,
    rows_that_come_back: usize,
    cursor: Cursor,
    saved_cursor: Option<Cursor>,
}

impl Terminal {
    pub fn change_the_size(&mut self, size: Size) -> Result<(), Failure> {
        if !size.is_within_the_limits() {
            return Err(Failure::SizeRefused);
        }
        if size == self.size {
            return Ok(());
        }
        let row_on_alternate = match self.in_use {
            ScreenInUse::Main => 0,
            ScreenInUse::Alternate => self.cursor.place.row,
        };
        let leaves_alternate = self.alternate.grid.rows_that_leave(size, row_on_alternate);
        let alternate = self
            .alternate
            .grid
            .cut_to(size, leaves_alternate)
            .map_err(Failure::NoMemory)?;
        let main = self.main_screen_at(size).map_err(Failure::NoMemory)?;
        self.history
            .reserve_for(&main.rows_for_the_history)
            .map_err(Failure::NoMemory)?;
        self.end_the_picture();
        self.alternate.grid = alternate;
        self.alternate.saved_cursor = self
            .alternate
            .saved_cursor
            .map(|saved| saved_after(saved, size, leaves_alternate));
        self.cursor = match self.in_use {
            ScreenInUse::Main => main.cursor,
            ScreenInUse::Alternate => cursor_after(self.cursor, size, leaves_alternate),
        };
        self.show_the_main_screen(main, size.columns);
        self.tab_stops.set_anew_in(Span {
            first: self.size.columns,
            end: size.columns,
        });
        self.margins = every_row_of(size);
        self.size = size;
        self.begin_another_number();
        self.main.grid.count_as_changed(every_row_of(size));
        self.alternate.grid.count_as_changed(every_row_of(size));
        Ok(())
    }

    fn main_screen_at(&self, size: Size) -> Result<NewMainScreen, TryReserveError> {
        let cursor = match self.in_use {
            ScreenInUse::Main => self.cursor,
            ScreenInUse::Alternate => self.cursor_left_on_the_main_screen,
        };
        let mut arrangement = self.arrange_the_main_screen(size, cursor)?;
        let rows_that_leave = rows_that_leave(&arrangement, size.rows);
        let rows_missing = if arrangement.is_the_last_row_in_use {
            usize::from(size.rows).saturating_sub(arrangement.rows_in_use)
        } else {
            0
        };
        let come_back = self.history.last_rows_at(
            size.columns,
            LastRows {
                count: rows_missing,
                left_out: arrangement.rows_taken_from_the_history,
            },
        )?;
        let shift = Shift {
            rows_that_leave,
            rows_that_come_back: come_back.len(),
            size,
        };
        let mut rows = mem::take(&mut arrangement.rows);
        let mut grid = Grid::beginning_with(
            size,
            come_back.into_iter().chain(rows.drain(rows_that_leave..)),
        )?;
        shift.note_the_prompt(&mut grid, &arrangement);
        Ok(NewMainScreen {
            grid,
            rows_taken_from_the_history: arrangement.rows_taken_from_the_history,
            rows_for_the_history: rows,
            rows_that_come_back: shift.rows_that_come_back,
            cursor: shift.place_of(arrangement.cursor),
            saved_cursor: arrangement
                .saved_cursor
                .map(|saved| shift.place_of_the_saved(saved)),
        })
    }

    fn show_the_main_screen(&mut self, main: NewMainScreen, columns: u16) {
        self.history
            .give_the_last_rows_back(main.rows_taken_from_the_history);
        self.history.change_the_columns(columns);
        self.history
            .give_the_last_rows_back(main.rows_that_come_back);
        for row in &main.rows_for_the_history {
            self.give_a_row_to_the_history(row);
        }
        self.main.grid = main.grid;
        self.main.saved_cursor = self
            .main
            .saved_cursor
            .zip(main.saved_cursor)
            .map(|(saved, cursor)| saved.moved_to(cursor));
        self.cursor_left_on_the_main_screen = main.cursor;
        self.looks.note_that_a_look_may_be_unused();
    }
}

fn cursor_after(cursor: Cursor, size: Size, rows_that_left: u16) -> Cursor {
    let column = cursor.place.column.min(size.last_column());
    let Some(row) = cursor.place.row.checked_sub(rows_that_left) else {
        return Cursor {
            place: Place { row: 0, column },
            ..Cursor::default()
        };
    };
    let (column, stand) = cursor.stand.carried_to(column, size.last_column());
    Cursor {
        place: Place {
            row: row.min(size.last_row()),
            column,
        },
        stand,
        came_into_the_row_by_the_wrap: cursor.came_into_the_row_by_the_wrap,
    }
}

fn rows_that_leave(arrangement: &Arrangement, rows: u16) -> usize {
    let too_many = arrangement.rows_in_use.saturating_sub(usize::from(rows));
    let at_the_top = if arrangement.is_the_last_row_in_use {
        too_many
    } else {
        too_many.max(arrangement.first_row_of_the_screen)
    };
    at_the_top.min(arrangement.rows.len())
}

fn saved_after(saved: SavedCursor, size: Size, rows_that_left: u16) -> SavedCursor {
    saved.moved_to(if saved.place.row < rows_that_left {
        Cursor::default()
    } else {
        cursor_after(cursor_of(saved), size, rows_that_left)
    })
}
