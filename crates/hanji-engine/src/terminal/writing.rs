use super::{LastCharacter, Terminal};
use crate::cell::Cell;
use crate::cursor::Stand;
use crate::look::Look;
use crate::look_table::LookNumber;
use crate::place::{Place, Span};
use crate::points::Points;
use crate::refusal::Refusal;
use crate::row::{End, Row};
use hanji_engine_rules::bounded_count;

const MOST_CELLS_OF_A_CHARACTER: u8 = 2;

impl Terminal {
    pub(super) fn print(&mut self, character: char) {
        if !character.is_control() {
            self.join_or_write(self.sets.shown(character));
        }
    }

    pub(super) fn repeat_the_last_character(&mut self, count: u16) {
        if let Some(last) = self.last_character {
            for _ in 0..bounded_count(count, self.size.columns) {
                self.write(last.points.as_slice(), last.cells);
            }
        }
    }

    pub(super) fn write(&mut self, points: &[char], cells: u8) {
        let cells = cells.min(MOST_CELLS_OF_A_CHARACTER);
        if points.is_empty() || cells == 0 || !self.make_room_for(cells) {
            return;
        }
        let character = LastCharacter {
            points: Points::of(points),
            cells,
            lacks_points: false,
        };
        let look = self.number_of_the_look();
        self.put_at_the_cursor(character, look);
    }

    pub(super) fn make_room_for(&mut self, cells: u8) -> bool {
        let wrapped_before_it = self.wrap_when_one_is_pending_before(cells);
        let Some(wrapped_for_its_width) = self.leave_a_row_without_room_for(cells) else {
            return false;
        };
        if self.modes.inserts {
            self.insert_room_for(cells, wrapped_before_it || wrapped_for_its_width);
        } else {
            self.empty_what_is_written_over(cells);
        }
        true
    }

    pub(super) fn put_at_the_cursor(&mut self, character: LastCharacter, look: LookNumber) {
        let Some((first, further)) = character.points.as_slice().split_first() else {
            return;
        };
        let Place { row, column } = self.cursor.place;
        let cell = if character.cells == 1 {
            Cell::of_one(*first, look)
        } else {
            Cell::first_of_two(*first, look)
        };
        if let Some(row) = self.row_to_change(row) {
            row.put(column, cell);
        }
        self.give_the_open_link_to(self.cursor.place);
        let lacks_points = !self.add_further_points(column, further);
        self.go_behind_a_character_that_ends_at(column + u16::from(character.cells));
        self.last_character = Some(LastCharacter {
            lacks_points,
            ..character
        });
    }

    pub(super) fn wrap_when_one_is_pending_before(&mut self, cells: u8) -> bool {
        self.cursor.stand == Stand::WrapPending
            && self.modes.wraps
            && self.wrap(self.end_of_the_row_before(cells))
    }

    fn end_of_the_row_before(&self, cells: u8) -> End {
        let keeps_its_gap = cells > 1
            && self
                .row(self.cursor.place.row)
                .is_some_and(Row::leaves_a_gap);
        if keeps_its_gap {
            End::SoftBehindAGap
        } else {
            End::Soft
        }
    }

    fn leave_a_row_without_room_for(&mut self, cells: u8) -> Option<bool> {
        let column = self.cursor.place.column;
        if column + u16::from(cells) <= self.size.columns {
            return Some(false);
        }
        if !self.modes.wraps {
            return None;
        }
        self.leave_the_last_cells_with_the_whole_look(Span {
            first: column,
            end: self.size.columns,
        });
        Some(self.wrap(End::SoftBehindAGap))
    }

    fn cells_at_the_cursor(&self, cells: u8) -> Span {
        let first = self.cursor.place.column;
        Span {
            first,
            end: first + u16::from(cells),
        }
    }

    fn insert_room_for(&mut self, cells: u8, wrapped_now: bool) {
        let changed = self.insert_cells(self.cells_at_the_cursor(cells));
        if changed.first == 0 && !wrapped_now {
            self.end_the_row_above(self.cursor.place.row);
        }
    }

    fn empty_what_is_written_over(&mut self, cells: u8) {
        let written = self.cells_at_the_cursor(cells);
        let Some(row) = self.row(self.cursor.place.row) else {
            return;
        };
        let splits_a_character = row.is_a_second_half(written.end);
        let has_a_look = row.has_a_look_in(written);
        let changed = if row.can_be_written_over(written) {
            if has_a_look {
                self.give_up_the_looks_of(written);
            }
            written
        } else {
            self.empty_cells(written)
        };
        let is_the_continuation = written.first == 0 && self.cursor.came_into_the_row_by_the_wrap;
        if changed.first == 0 && !is_the_continuation {
            self.end_the_row_above(self.cursor.place.row);
        } else if written.first == 0 && splits_a_character {
            self.make_the_gap_above_a_cell_of_its_line(self.cursor.place.row);
        }
    }

    pub(super) fn add_further_points(&mut self, column: u16, points: &[char]) -> bool {
        let row = self.cursor.place.row;
        points.is_empty()
            || self
                .with_room(|terminal| {
                    terminal
                        .row_to_change(row)
                        .map_or(Ok(()), |row| row.add_further_points(column, points))?;
                    Ok(())
                })
                .is_some()
    }

    pub(super) fn go_behind_a_character_that_ends_at(&mut self, end: u16) {
        if end < self.size.columns {
            self.cursor.place.column = end;
            self.cursor.stand = Stand::BeforeTheNextCharacter;
        } else {
            self.cursor.place.column = self.size.last_column();
            self.cursor.stand = if self.modes.wraps {
                Stand::WrapPending
            } else {
                Stand::OnTheCharacterInTheLastColumn
            };
        }
    }

    pub(super) fn empty_cell(&mut self) -> Cell {
        if let Some(number) = self.pen.number_of_an_emptied_cell() {
            return Cell::empty(number);
        }
        let look = self.pen.look().of_an_emptied_cell();
        let Some(number) = self.number_kept_for(look) else {
            return Cell::empty(LookNumber::DEFAULT);
        };
        self.pen.keep_the_number_of_an_emptied_cell(number);
        Cell::empty(number)
    }

    pub(super) fn number_of_the_look(&mut self) -> LookNumber {
        if let Some(number) = self.pen.number() {
            return number;
        }
        let Some(number) = self.number_kept_for(self.pen.look()) else {
            return LookNumber::DEFAULT;
        };
        self.pen.keep_the_number(number);
        number
    }

    pub(super) fn number_kept_for(&mut self, look: Look) -> Option<LookNumber> {
        self.with_room(|terminal| terminal.find_a_number_for(look))
            .flatten()
    }

    fn find_a_number_for(&mut self, look: Look) -> Result<Option<LookNumber>, Refusal> {
        let found = self.looks.number_of(look)?;
        if found.is_some() || !self.looks.may_make_room() {
            return Ok(found);
        }
        self.free_the_unused_looks()?;
        Ok(self.looks.number_of(look)?)
    }

    fn free_the_unused_looks(&mut self) -> Result<(), Refusal> {
        let mut used = self.looks.no_look_used()?;
        used.add(&self.main.grid);
        used.add(&self.alternate.grid);
        self.pen.forget_the_numbers();
        if self.looks.may_hold_unused_looks() {
            self.history
                .note_the_last_line_of_each_look(&mut self.looks);
            self.looks
                .keep_only(&used, |line| self.history.holds_the_line(line));
        }
        while self.looks.is_full_with_looks_beside(&used)
            && self.history.let_the_oldest_line_go(&mut self.looks, &used)
        {}
        self.looks.note_that_the_search_for_room_ended();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::cell::Kind;
    use crate::terminal::{Place, Size, Terminal};

    fn terminal() -> Terminal {
        Terminal::new(Size {
            columns: 4,
            rows: 2,
        })
        .unwrap()
    }

    fn cell_in(terminal: &Terminal, row: u16, column: u16) -> (Kind, String) {
        let cell = terminal.cell(Place { row, column }).unwrap();
        (cell.kind, cell.points.as_slice().iter().collect())
    }

    #[test]
    fn a_character_is_written_with_all_its_points_and_repeated_with_them() {
        let mut terminal = terminal();
        terminal.write(&['e', '\u{301}'], 1);
        terminal.repeat_the_last_character(1);
        for column in 0..2 {
            assert_eq!(
                cell_in(&terminal, 0, column),
                (Kind::OneCell, "e\u{301}".to_owned())
            );
        }
        assert_eq!(cell_in(&terminal, 0, 2), (Kind::Empty, String::new()));
    }

    #[test]
    fn a_character_of_2_cells_takes_two_and_the_cursor_goes_behind_it() {
        let mut terminal = terminal();
        terminal.write(&['a', 'b'], 2);
        assert_eq!(
            cell_in(&terminal, 0, 0),
            (Kind::FirstOfTwo, "ab".to_owned())
        );
        assert_eq!(cell_in(&terminal, 0, 1), (Kind::SecondOfTwo, String::new()));
        assert_eq!(terminal.cursor(), Place { row: 0, column: 2 });
    }

    #[test]
    fn a_character_over_one_with_further_points_takes_none_of_them() {
        let mut terminal = terminal();
        terminal.write(&['e', '\u{301}'], 1);
        terminal.write(&['f', '\u{302}'], 1);
        terminal.take(b"\rx");
        assert_eq!(cell_in(&terminal, 0, 0), (Kind::OneCell, "x".to_owned()));
        assert_eq!(
            cell_in(&terminal, 0, 1),
            (Kind::OneCell, "f\u{302}".to_owned())
        );
    }

    #[test]
    fn a_character_without_cells_or_without_points_is_not_written() {
        let mut terminal = terminal();
        terminal.write(&['a'], 0);
        terminal.write(&[], 1);
        assert_eq!(cell_in(&terminal, 0, 0), (Kind::Empty, String::new()));
        assert_eq!(terminal.cursor(), Place { row: 0, column: 0 });
    }
}
