use super::{Cell, LookNumber, Row, ScreenInUse, Span, Terminal};
use crate::cursor::Stand;
use crate::row::End;
use hanji_engine_rules::{bounded_count, forward_within};

impl Terminal {
    pub(super) fn end_the_row_above(&mut self, row: u16) {
        match (row.checked_sub(1), self.in_use) {
            (Some(row_above), ScreenInUse::Main | ScreenInUse::Alternate) => {
                self.set_the_end_of_the_row(row_above, End::Hard);
            }
            (None, ScreenInUse::Main) => self.history.end_the_last_row(&self.looks),
            (None, ScreenInUse::Alternate) => {}
        }
    }

    pub(super) fn make_the_gap_above_a_cell_of_its_line(&mut self, row: u16) {
        if let Some(row_above) = row.checked_sub(1)
            && self.row(row_above).is_some_and(Row::leaves_a_gap)
        {
            self.set_the_end_of_the_row(row_above, End::Soft);
        }
    }

    pub(super) fn empty_cells(&mut self, span: Span) -> Span {
        let empty = self.empty_cell();
        self.change_cells(|row| row.erase(span, empty))
            .unwrap_or(span)
    }

    pub(super) fn insert_cells(&mut self, span: Span) -> Span {
        let empty = self.empty_cell();
        self.change_cells(|row| row.insert(span, empty))
            .unwrap_or(span)
    }

    fn delete_cells(&mut self, span: Span) -> Span {
        let empty = self.empty_cell();
        self.change_cells(|row| row.delete(span, empty))
            .unwrap_or(span)
    }

    fn change_cells(&mut self, change: impl FnOnce(&mut Row) -> Span) -> Option<Span> {
        let row = self.cursor.place.row;
        let changed = self.row_to_change(row).map(change);
        self.looks.note_that_a_look_may_be_unused();
        changed
    }

    pub(super) fn give_up_the_looks_of(&mut self, span: Span) {
        let row = self.cursor.place.row;
        if let Some(row) = self.row_to_change(row) {
            row.erase(span, Cell::empty(LookNumber::DEFAULT));
        }
        self.looks.note_that_a_look_may_be_unused();
    }

    fn end_what_the_change_parts(&mut self, changed: Span) {
        if changed.first == 0 {
            self.end_the_row_above(self.cursor.place.row);
        }
        self.cursor.stand = Stand::BeforeTheNextCharacter;
    }

    pub(super) fn erase_cells(&mut self, span: Span) {
        let changed = self.empty_cells(span);
        self.end_what_the_change_parts(changed);
    }

    pub(super) fn leave_the_last_cells_with_the_whole_look(&mut self, span: Span) {
        let empty = self.empty_cell();
        let with_the_whole_look = Cell::empty(self.number_of_the_look());
        let changed = self.change_cells(|row| {
            let changed = row.erase(span, empty);
            for column in span.numbers() {
                row.put(column, with_the_whole_look);
            }
            changed
        });
        self.end_what_the_change_parts(changed.unwrap_or(span));
    }

    fn cells_from_the_cursor(&self, count: u16) -> Span {
        let first = self.cursor.place.column;
        Span {
            first,
            end: forward_within(first, count, self.size.columns),
        }
    }

    pub(super) fn erase_a_count_of_cells(&mut self, count: u16) {
        self.erase_cells(self.cells_from_the_cursor(count));
    }

    pub(super) fn insert_a_count_of_cells(&mut self, count: u16) {
        let changed = self.insert_cells(self.cells_from_the_cursor(count));
        self.end_what_the_change_parts(changed);
    }

    pub(super) fn delete_a_count_of_cells(&mut self, count: u16) {
        let changed = self.delete_cells(self.cells_from_the_cursor(count));
        self.end_what_the_change_parts(changed);
    }

    pub(super) fn erase_the_row_from_the_cursor_on(&mut self) {
        if self.cursor.stand != Stand::WrapPending {
            self.erase_a_count_of_cells(self.size.columns);
        }
    }

    pub(super) fn erase_the_row_up_to_the_cursor(&mut self) {
        self.erase_cells(Span {
            first: 0,
            end: self.cursor.place.column + 1,
        });
    }

    pub(super) fn erase_the_row(&mut self) {
        self.erase_cells(Span {
            first: 0,
            end: self.size.columns,
        });
    }

    pub(super) fn erase_the_screen_from_the_cursor_on(&mut self) {
        self.erase_the_row_from_the_cursor_on();
        self.erase_rows(Span {
            first: self.cursor.place.row + 1,
            end: self.size.rows,
        });
    }

    pub(super) fn erase_the_screen_up_to_the_cursor(&mut self) {
        self.erase_rows(Span {
            first: 0,
            end: self.cursor.place.row,
        });
        self.erase_the_row_up_to_the_cursor();
    }

    pub(super) fn erase_the_screen(&mut self) {
        self.erase_rows(super::every_row_of(self.size));
        self.cursor.stand = Stand::BeforeTheNextCharacter;
    }

    fn erase_rows(&mut self, rows: Span) {
        if rows.count() == 0 {
            return;
        }
        self.end_the_row_above(rows.first);
        self.clear_rows(rows);
    }

    pub(super) fn clear_rows(&mut self, rows: Span) {
        self.clear_rows_whose_looks_are_kept(rows);
        self.looks.note_that_a_look_may_be_unused();
    }

    fn clear_rows_whose_looks_are_kept(&mut self, rows: Span) {
        let empty = self.empty_cell();
        self.grid_to_change(rows).clear(rows, empty);
    }

    pub(super) fn scroll_up(&mut self, count: u16) {
        let region = self.margins;
        let count = bounded_count(count, region.count());
        self.end_the_last_row_of(region);
        if region.first == 0 && self.in_use == ScreenInUse::Main {
            self.give_the_first_rows_to_the_history(count);
            let rows_below = Span {
                first: region.end,
                end: self.size.rows,
            };
            self.grid_to_change(rows_below).count_as_changed(rows_below);
        } else {
            self.end_the_row_above(region.first);
            self.looks.note_that_a_look_may_be_unused();
        }
        self.move_rows_up(region, count);
    }

    fn end_the_last_row_of(&mut self, region: Span) {
        if region.end < self.size.rows {
            self.end_the_row_above(region.end);
        }
    }

    pub(super) fn scroll_down(&mut self, count: u16) {
        self.move_rows_down(self.margins, count);
    }

    fn move_rows_up(&mut self, region: Span, count: u16) {
        self.grid_to_change(region).move_up(region, count);
        self.clear_rows_whose_looks_are_kept(Span {
            first: region.end.saturating_sub(count),
            end: region.end,
        });
        self.cursor.came_into_the_row_by_the_wrap = false;
    }

    fn move_rows_down(&mut self, region: Span, count: u16) {
        let count = bounded_count(count, region.count());
        self.end_the_row_above(region.first);
        self.end_the_row_above(region.end.saturating_sub(count));
        self.grid_to_change(region).move_down(region, count);
        self.clear_rows(Span {
            first: region.first,
            end: region.first + count,
        });
        self.cursor.came_into_the_row_by_the_wrap = false;
    }

    fn rows_from_the_cursor_to_the_margin(&self) -> Option<Span> {
        let row = self.cursor.place.row;
        self.margins.holds(row).then_some(Span {
            first: row,
            end: self.margins.end,
        })
    }

    pub(super) fn insert_rows(&mut self, count: u16) {
        if let Some(region) = self.rows_from_the_cursor_to_the_margin() {
            self.move_rows_down(region, count);
            self.go_to_column(0);
        }
    }

    pub(super) fn delete_rows(&mut self, count: u16) {
        if let Some(region) = self.rows_from_the_cursor_to_the_margin() {
            self.end_the_row_above(region.first);
            self.end_the_last_row_of(region);
            self.move_rows_up(region, bounded_count(count, region.count()));
            self.looks.note_that_a_look_may_be_unused();
            self.go_to_column(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::row::Row;
    use crate::terminal::{Size, Terminal};

    const SIZE: Size = Size {
        columns: 80,
        rows: 24,
    };
    const THAT_CHANGE_CELLS_BY_A_COUNT: [char; 8] = ['S', 'T', 'L', 'M', '@', 'P', 'X', 'b'];
    const THAT_ERASE_BY_A_CHOICE: [char; 2] = ['J', 'K'];

    fn written_cells_of(terminal: &Terminal) -> usize {
        terminal
            .main
            .grid
            .rows()
            .map(Row::count_of_written_cells)
            .sum()
    }

    fn cells_and_rows_of_the_history_written_by(sequence: &str) -> (usize, usize) {
        let mut terminal = Terminal::new(SIZE).unwrap();
        let every_cell = usize::from(SIZE.columns) * usize::from(SIZE.rows);
        terminal.take("x".repeat(every_cell).as_bytes());
        terminal.take(b"\x1B[3;5H\x1B[44m");
        let before = written_cells_of(&terminal);
        terminal.take(sequence.as_bytes());
        (
            written_cells_of(&terminal) - before,
            terminal.count_of_rows_of_the_history(),
        )
    }

    #[test]
    fn as_many_cells_are_written_for_the_count_65535_as_for_the_count_80() {
        for last in THAT_CHANGE_CELLS_BY_A_COUNT {
            let with_80 = cells_and_rows_of_the_history_written_by(&format!("\x1B[80{last}"));
            let with_65535 = cells_and_rows_of_the_history_written_by(&format!("\x1B[65535{last}"));
            assert_ne!(with_80.0, 0, "{last}");
            assert_eq!(with_65535, with_80, "{last}");
        }
    }

    #[test]
    fn an_erasure_whose_choice_is_80_or_65535_writes_no_cell() {
        for last in THAT_ERASE_BY_A_CHOICE {
            for choice in [80, 65_535] {
                let written =
                    cells_and_rows_of_the_history_written_by(&format!("\x1B[{choice}{last}"));
                assert_eq!(written, (0, 0), "{choice}{last}");
            }
        }
    }

    #[test]
    fn each_cell_that_a_sequence_writes_is_counted() {
        for (sequence, cells) in [
            ("\x1B[2X", 2),
            ("\x1B[K", 76),
            ("\x1B[2K", 80),
            ("\x1B[2J", 80 * 24),
            ("\x1B[2S", 80 * 2),
            ("\x1B[2@", 2 + 76),
            ("\x1B[2P", 2 + 76),
        ] {
            assert_eq!(
                cells_and_rows_of_the_history_written_by(sequence).0,
                cells,
                "{sequence:?}"
            );
        }
    }
}
