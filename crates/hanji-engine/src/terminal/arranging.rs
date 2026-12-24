use std::collections::TryReserveError;
use std::iter;

use super::{Cell, Color, Kind, LookNumber, Place, Row, SavedCursor, ScreenInUse, Size, Terminal};
use crate::cursor::{Cursor, Stand};
use crate::history::{Placed, WrappedRows};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Standing {
    pub row: usize,
    pub column: u16,
    pub stand: Stand,
    pub came_into_the_row_by_the_wrap: bool,
}

#[derive(Debug)]
pub struct Arrangement {
    pub rows: Vec<Row>,
    pub first_row_of_the_screen: usize,
    pub rows_in_use: usize,
    pub is_the_last_row_in_use: bool,
    pub row_of_the_prompt: Option<usize>,
    pub rows_of_the_prompt_above: usize,
    pub rows_taken_from_the_history: usize,
    pub cursor: Standing,
    pub saved_cursor: Option<Standing>,
}

#[derive(Debug)]
struct Followed {
    from: Cursor,
    now: Option<Standing>,
}

impl Followed {
    fn new(cursor: Cursor) -> Self {
        Self {
            from: cursor,
            now: None,
        }
    }

    fn standing(&self) -> Standing {
        self.now.unwrap_or_else(|| standing_of(self.from))
    }

    fn cells_up_to_it_in(&self, row: u16) -> u16 {
        if self.from.place.row == row {
            self.from.place.column + 1
        } else {
            0
        }
    }

    fn stay_right_of(&mut self, end_of_the_line: Place, next: CellOfARow) {
        let cells_behind_the_next = next.last_column - next.column;
        let is_right_of_it = self.from.place.row == end_of_the_line.row
            && self.from.place.column >= end_of_the_line.column;
        if is_right_of_it && self.from.place.column > cells_behind_the_next {
            self.from.place.column = cells_behind_the_next;
            self.stand_at(CellOfARow {
                column: next.last_column,
                ..next
            });
        }
    }

    fn stand_at(&mut self, cell: CellOfARow) {
        self.now = Some(standing_at(cell, self.from.stand));
    }

    fn follow(&mut self, cell: Place, placed: Placed) {
        let Some(cells_before) = self.from.place.column.checked_sub(cell.column) else {
            return;
        };
        if self.now.is_some() || self.from.place.row != cell.row || cells_before >= placed.cells {
            return;
        }
        let keeps_its_stand = placed.fills_the_row && cells_before + 1 == placed.cells;
        let (column, stand) = match self.from.stand {
            Stand::WrapPending if !placed.fills_the_row => {
                (placed.column + placed.cells, Stand::BeforeTheNextCharacter)
            }
            stand if keeps_its_stand => (placed.column + cells_before, stand),
            Stand::WrapPending
            | Stand::OnTheCharacterInTheLastColumn
            | Stand::BeforeTheNextCharacter => {
                (placed.column + cells_before, Stand::BeforeTheNextCharacter)
            }
        };
        self.now = Some(Standing {
            row: placed.row,
            column,
            stand,
            came_into_the_row_by_the_wrap: column == 0 && placed.goes_on_from_the_row_above,
        });
    }

    fn leave_the_gap(&mut self, gap: Place, next: CellOfARow) {
        if self.now.is_some() || self.from.place != gap {
            return;
        }
        if self.from.stand == Stand::WrapPending {
            self.stand_at(next);
        } else {
            self.from = Cursor {
                place: Place {
                    row: gap.row + 1,
                    column: 0,
                },
                ..Cursor::default()
            };
        }
    }

    fn is_not_followed_in(&self, row: u16) -> bool {
        self.now.is_none() && self.from.place.row == row
    }

    fn stay_in_the_row(&mut self, row: usize, last_column: u16) {
        self.stand_at(CellOfARow {
            row,
            column: self.from.place.column.min(last_column),
            last_column,
        });
    }
}

#[derive(Clone, Copy, Debug)]
struct CellOfARow {
    row: usize,
    column: u16,
    last_column: u16,
}

fn standing_at(cell: CellOfARow, stand: Stand) -> Standing {
    let (column, stand) = stand.carried_to(cell.column, cell.last_column);
    Standing {
        row: cell.row,
        column,
        stand,
        came_into_the_row_by_the_wrap: false,
    }
}

fn at_its_place_alone(cursor: Cursor) -> Cursor {
    Cursor {
        place: cursor.place,
        ..Cursor::default()
    }
}

fn standing_of(cursor: Cursor) -> Standing {
    Standing {
        row: usize::from(cursor.place.row),
        column: cursor.place.column,
        stand: cursor.stand,
        came_into_the_row_by_the_wrap: cursor.came_into_the_row_by_the_wrap,
    }
}

pub fn cursor_of(saved: SavedCursor) -> Cursor {
    Cursor {
        place: saved.place,
        stand: saved.stand,
        came_into_the_row_by_the_wrap: saved.came_into_the_row_by_the_wrap,
    }
}

#[derive(Debug)]
struct Rewrapping {
    rows: WrappedRows,
    empty_cells_that_wait: usize,
    empty_cells_of_the_history: usize,
    first_row_of_the_screen: Option<usize>,
    row_of_the_last_character: usize,
    cursor: Followed,
    saved_cursor: Option<Followed>,
    saved_cursor_waits_for_the_main_screen: bool,
}

impl Rewrapping {
    fn cursors(&mut self) -> impl Iterator<Item = &mut Followed> {
        iter::once(&mut self.cursor).chain(self.saved_cursor.as_mut())
    }

    fn cells_up_to_the_cursors_in(&self, row: u16) -> u16 {
        iter::once(&self.cursor)
            .chain(self.saved_cursor.as_ref())
            .map(|cursor| cursor.cells_up_to_it_in(row))
            .fold(0, u16::max)
    }

    fn next_cell(&self) -> CellOfARow {
        let columns = usize::from(self.rows.columns()).max(1);
        let begun = usize::from(self.rows.cells_in_the_present_row()) + self.empty_cells_that_wait;
        CellOfARow {
            row: self.rows.present_row() + begun / columns,
            column: u16::try_from(begun % columns).unwrap_or(u16::MAX),
            last_column: self.last_column(),
        }
    }

    fn row_of_the_first_cell_of(&self, next: &Row) -> usize {
        let cell = self.next_cell();
        let has_no_room = next.begins_with_two_cells() && cell.column == cell.last_column;
        cell.row + usize::from(has_no_room)
    }

    fn last_column(&self) -> u16 {
        self.rows.columns().saturating_sub(1)
    }

    fn keep_the_saved_cursor_right_of(&mut self, end_of_the_line: Place) {
        let next = self.next_cell();
        if let Some(saved) = &mut self.saved_cursor
            && !self.saved_cursor_waits_for_the_main_screen
        {
            saved.stay_right_of(end_of_the_line, next);
        }
    }

    fn begin_a_line(&mut self) -> Result<(), TryReserveError> {
        self.empty_cells_that_wait = 0;
        self.rows.begin_a_line()
    }

    fn add(&mut self, index: u16, terminal: &Terminal) -> Result<(), TryReserveError> {
        let grid = &terminal.main.grid;
        let Some(row) = grid.row(index) else {
            return Ok(());
        };
        let next_is_cleared = terminal.first_row_that_the_shell_draws_again() == index + 1;
        let ends_the_line = !row.ends_softly() || next_is_cleared;
        let leaves_a_gap = row.leaves_a_gap()
            && !next_is_cleared
            && grid.row(index + 1).is_some_and(Row::begins_with_two_cells);
        let cells_of_the_line = if ends_the_line {
            terminal.cells_with_text_or_a_background_in(row)
        } else {
            row.cells_of_the_line()
        };
        if !row.ends_softly() {
            self.keep_the_saved_cursor_right_of(Place {
                row: index,
                column: cells_of_the_line,
            });
        }
        let cells_up_to_the_cursors = self.cells_up_to_the_cursors_in(index);
        let cells = if ends_the_line {
            cells_of_the_line.max(cells_up_to_the_cursors)
        } else if row.leaves_a_gap() && !leaves_a_gap {
            row.columns()
        } else {
            cells_of_the_line
        };
        for (column, (cell, further_points)) in (0..cells).zip(row.characters()) {
            if cell.kind() == Kind::SecondOfTwo {
                continue;
            }
            if cell == Cell::empty(LookNumber::DEFAULT) && column >= cells_up_to_the_cursors {
                self.empty_cells_that_wait += 1;
                continue;
            }
            self.add_the_empty_cells_that_wait()?;
            let placed = self.rows.add(cell)?;
            self.rows
                .complete_the_last_cell(further_points, row.link_at(column))?;
            self.first_row_of_the_screen.get_or_insert(placed.row);
            let from = Place { row: index, column };
            self.cursors()
                .for_each(|cursor| cursor.follow(from, placed));
            if cell.kind() != Kind::Empty {
                self.row_of_the_last_character = placed.row;
            }
        }
        if leaves_a_gap {
            let gap = Place {
                row: index,
                column: cells,
            };
            let next = self.next_cell();
            self.cursors()
                .for_each(|cursor| cursor.leave_the_gap(gap, next));
        }
        Ok(())
    }

    fn add_the_empty_cells_that_wait(&mut self) -> Result<(), TryReserveError> {
        while let Some(left) = self.empty_cells_that_wait.checked_sub(1) {
            let placed = self.rows.add(Cell::empty(LookNumber::DEFAULT))?;
            self.empty_cells_that_wait = left;
            if let Some(left_of_the_history) = self.empty_cells_of_the_history.checked_sub(1) {
                self.empty_cells_of_the_history = left_of_the_history;
            } else {
                self.first_row_of_the_screen.get_or_insert(placed.row);
            }
        }
        Ok(())
    }

    fn last_row_with_text_or_the_cursor(&self) -> usize {
        self.cursor
            .standing()
            .row
            .max(self.row_of_the_last_character)
    }

    fn begin_the_row(&mut self) {
        self.row_of_the_last_character = self.rows.present_row();
    }

    fn end_the_row(&mut self, index: u16) {
        let last_column = self.last_column();
        let row = self.row_of_the_last_character;
        self.cursors()
            .filter(|cursor| cursor.is_not_followed_in(index))
            .for_each(|cursor| cursor.stay_in_the_row(row, last_column));
        if index == 0 {
            self.first_row_of_the_screen
                .get_or_insert(self.rows.present_row());
        }
    }
}

impl Terminal {
    fn cells_with_text_or_a_background_in(&self, row: &Row) -> u16 {
        row.cells_up_to_the_last(|cell| {
            cell.kind() != Kind::Empty || self.look(cell.look()).background != Color::Default
        })
    }

    pub(super) fn arrange_the_main_screen(
        &self,
        size: Size,
        cursor: Cursor,
    ) -> Result<Arrangement, TryReserveError> {
        if size.columns == self.size.columns {
            return self.leave_the_rows_as_they_are(cursor);
        }
        let above = match self.in_use {
            ScreenInUse::Main => self.rows_of_the_prompt_in_the_history(),
            ScreenInUse::Alternate => 0,
        };
        if above > 0 {
            self.empty_the_rows_of_the_prompt(size.columns, above)
        } else {
            self.wrap_the_lines_again(size, cursor)
        }
    }

    #[must_use]
    pub fn rows_of_the_prompt_in_the_history(&self) -> usize {
        usize::try_from(self.main.grid.rows_of_the_prompt_above())
            .unwrap_or(usize::MAX)
            .min(self.history.count_of_rows())
    }

    fn empty_the_rows_of_the_prompt(
        &self,
        columns: u16,
        above: usize,
    ) -> Result<Arrangement, TryReserveError> {
        let line_above = self
            .history
            .line_that_goes_on_into_the_last_rows(above, &self.looks);
        let mut rows = match &line_above {
            Some(line) => self.history.wrap_the_start_of_a_line(line, columns)?,
            None => Vec::new(),
        };
        let row_of_the_prompt = rows.len();
        let first_row_of_the_screen = row_of_the_prompt + above;
        let emptied = above + usize::from(self.size.rows);
        rows.try_reserve_exact(emptied)?;
        for _ in 0..emptied {
            rows.push(Row::new(columns)?);
        }
        let last_column = columns.saturating_sub(1);
        let standing_in_its_row = |cursor: Cursor| {
            let cell = CellOfARow {
                row: first_row_of_the_screen + usize::from(cursor.place.row),
                column: cursor.place.column.min(last_column),
                last_column,
            };
            standing_at(cell, cursor.stand)
        };
        let cursor = standing_in_its_row(at_its_place_alone(self.cursor));
        Ok(Arrangement {
            first_row_of_the_screen,
            rows_in_use: cursor.row + 1,
            is_the_last_row_in_use: cursor.row + 1 == rows.len(),
            row_of_the_prompt: Some(row_of_the_prompt),
            rows_of_the_prompt_above: 0,
            rows_taken_from_the_history: above + line_above.map_or(0, |line| line.rows),
            rows,
            cursor,
            saved_cursor: self
                .main
                .saved_cursor
                .map(cursor_of)
                .map(standing_in_its_row),
        })
    }

    fn leave_the_rows_as_they_are(&self, cursor: Cursor) -> Result<Arrangement, TryReserveError> {
        let grid = &self.main.grid;
        let mut rows = Vec::new();
        rows.try_reserve_exact(usize::from(self.size.rows))?;
        for row in (0..self.size.rows).filter_map(|row| grid.row(row)) {
            rows.push(row.cut_to(self.size.columns)?);
        }
        let last_in_use = grid
            .last_row_with_text_above(self.size.rows)
            .max(cursor.place.row);
        Ok(Arrangement {
            rows,
            first_row_of_the_screen: 0,
            rows_in_use: usize::from(last_in_use) + 1,
            is_the_last_row_in_use: last_in_use == self.size.last_row(),
            row_of_the_prompt: grid.row_of_the_prompt().map(usize::from),
            rows_of_the_prompt_above: self.rows_of_the_prompt_in_the_history(),
            rows_taken_from_the_history: 0,
            cursor: standing_of(cursor),
            saved_cursor: self.main.saved_cursor.map(cursor_of).map(standing_of),
        })
    }

    fn wrap_the_lines_again(
        &self,
        size: Size,
        cursor: Cursor,
    ) -> Result<Arrangement, TryReserveError> {
        let grid = &self.main.grid;
        let columns = size.columns;
        let goes_without_empty_rows = columns > self.size.columns && size.rows < self.size.rows;
        let cleared_from = self.first_row_that_the_shell_draws_again();
        let last_in_use = grid
            .last_row_with_text_above(cleared_from)
            .max(cursor.place.row);
        let mut rows = WrappedRows::new(columns, 0..usize::MAX)?;
        let empty_cells_that_wait = if cleared_from == 0 {
            self.history
                .read_the_last_line_as_one_that_ends(&mut rows, &self.looks)?;
            0
        } else {
            self.history
                .read_the_line_that_goes_on(&mut rows, grid.row(0))?
        };
        let mut rewrapping = Rewrapping {
            empty_cells_that_wait,
            empty_cells_of_the_history: empty_cells_that_wait,
            rows,
            first_row_of_the_screen: None,
            row_of_the_last_character: 0,
            cursor: Followed::new(if cursor.place.row < cleared_from {
                cursor
            } else {
                at_its_place_alone(cursor)
            }),
            saved_cursor: self.main.saved_cursor.map(cursor_of).map(Followed::new),
            saved_cursor_waits_for_the_main_screen: self
                .the_cursor_waits_for_the_end_of_the_alternate_screen(),
        };
        let mut has_a_line = !self.history.last_row_goes_on();
        let mut goes_on = !has_a_line;
        let mut rows_in_use = 0;
        let above = self.rows_of_the_prompt_in_the_history();
        let beginning_in_the_history =
            (above > 0).then(|| self.history.beginning_of_the_last_rows_at(columns, above));
        let mut row_of_the_prompt =
            beginning_in_the_history.map(|beginning| beginning.row_in_the_line_that_goes_on);
        for index in 0..self.size.rows {
            let Some(row) = grid.row(index) else {
                break;
            };
            let is_cleared = index >= cleared_from;
            if !has_a_line && (!goes_on || is_cleared) {
                rewrapping.begin_a_line()?;
                row_of_the_prompt =
                    row_of_the_prompt.map(|row| row.min(rewrapping.rows.present_row()));
            }
            has_a_line = false;
            rewrapping.begin_the_row();
            if beginning_in_the_history.is_none() && grid.row_of_the_prompt() == Some(index) {
                row_of_the_prompt = Some(rewrapping.row_of_the_first_cell_of(row));
            }
            if !is_cleared {
                rewrapping.add(index, self)?;
            }
            rewrapping.end_the_row(index);
            if index == last_in_use {
                rows_in_use = 1 + if goes_without_empty_rows {
                    rewrapping.last_row_with_text_or_the_cursor()
                } else {
                    rewrapping.rows.present_row()
                };
            }
            goes_on = row.ends_softly() && !is_cleared;
        }
        Ok(Arrangement {
            first_row_of_the_screen: rewrapping.first_row_of_the_screen.unwrap_or(0),
            rows_in_use,
            is_the_last_row_in_use: last_in_use == self.size.last_row(),
            row_of_the_prompt,
            rows_of_the_prompt_above: beginning_in_the_history
                .map_or(0, |beginning| beginning.rows_above_the_line_that_goes_on),
            rows_taken_from_the_history: 0,
            cursor: rewrapping.cursor.standing(),
            saved_cursor: rewrapping.saved_cursor.map(|saved| saved.standing()),
            rows: rewrapping.rows.into_rows(),
        })
    }

    fn first_row_that_the_shell_draws_again(&self) -> u16 {
        match self.in_use {
            ScreenInUse::Main => self.main.grid.row_of_the_prompt(),
            ScreenInUse::Alternate => None,
        }
        .unwrap_or(self.size.rows)
    }
}
