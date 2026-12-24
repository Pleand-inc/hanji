use super::{LastCharacter, LookNumber, Place, Points, Span, Terminal};
use crate::cell::Cell;
use crate::unicode::cells_of_one_that_no_other_joins;

fn cell_of_one_that_no_other_joins(character: char, look: LookNumber) -> Option<Cell> {
    match cells_of_one_that_no_other_joins(character)? {
        1 => Some(Cell::of_one(character, look)),
        _ => Some(Cell::first_of_two(character, look)),
    }
}

impl Terminal {
    pub(super) fn print_letters(&mut self, letters: &[u8]) {
        let mut left = letters;
        while let Some((first, behind)) = left.split_first() {
            let count = self.write_letters_at_once(left);
            left = if count == 0 {
                self.print(char::from(*first));
                behind
            } else {
                left.get(count..).unwrap_or_default()
            };
        }
    }

    pub(super) fn print_characters(&mut self, text: &str) {
        let mut left = text;
        while let Some(first) = left.chars().next() {
            let mut bytes = self.write_characters_at_once(left);
            if bytes == 0 {
                self.print(first);
                bytes = first.len_utf8();
            }
            left = left.get(bytes..).unwrap_or_default();
        }
    }

    fn write_letters_at_once(&mut self, letters: &[u8]) -> usize {
        if !self.sets.leave_letters_as_they_are() || !self.the_next_one_joins_and_moves_nothing() {
            return 0;
        }
        self.wrap_when_one_is_pending_before(1);
        let span = self.cells_to_write_over(letters.len());
        let letters = letters.get(..usize::from(span.count())).unwrap_or_default();
        let (Some(last), Some(look)) = (letters.last(), self.number_that_the_look_has()) else {
            return 0;
        };
        self.leave_the_row_above_a_change_at(span.first);
        let Some(row) = self.row_to_change(self.cursor.place.row) else {
            return 0;
        };
        let covered_a_look = row.has_a_look_in(span);
        row.put_letters(
            span.first,
            letters
                .iter()
                .map(|letter| Cell::of_a_letter(*letter, look)),
        );
        if covered_a_look {
            self.looks.note_that_a_look_may_be_unused();
        }
        self.go_behind_a_character_that_ends_at(span.end);
        self.last_character = Some(LastCharacter {
            points: Points::of(&[char::from(*last)]),
            cells: 1,
            lacks_points: false,
        });
        letters.len()
    }

    fn write_characters_at_once(&mut self, text: &str) -> usize {
        let Some(cells_of_the_first) = text
            .chars()
            .next()
            .and_then(cells_of_one_that_no_other_joins)
        else {
            return 0;
        };
        if !self.the_next_one_joins_and_moves_nothing() {
            return 0;
        }
        self.wrap_when_one_is_pending_before(cells_of_the_first);
        let span = self.cells_to_write_over(text.len());
        if span.count() < u16::from(cells_of_the_first) {
            return 0;
        }
        let Some(look) = self.number_that_the_look_has() else {
            return 0;
        };
        self.leave_the_row_above_a_change_at(span.first);
        let Some(row) = self.row_to_change(self.cursor.place.row) else {
            return 0;
        };
        let mut last: Option<(char, Cell)> = None;
        let cells = text.chars().map_while(|character| {
            let repeated = last.filter(|(before, _)| *before == character);
            let cell = match repeated {
                Some((_, cell)) => cell,
                None => cell_of_one_that_no_other_joins(character, look)?,
            };
            last = Some((character, cell));
            Some(cell)
        });
        let put = row.put_characters(span, cells);
        if put.covered_a_look {
            self.looks.note_that_a_look_may_be_unused();
        }
        self.go_behind_a_character_that_ends_at(put.end);
        self.last_character = put.last.map(|last| LastCharacter {
            points: Points::of(last.character().as_slice()),
            cells: if last.is_the_first_of_two() { 2 } else { 1 },
            lacks_points: false,
        });
        put.bytes
    }

    fn the_next_one_joins_and_moves_nothing(&self) -> bool {
        !self.modes.inserts
            && self.open_link.is_none()
            && self.last_character.is_none_or(|last| !last.lacks_points)
            && self
                .place_of_the_character_before_the_cursor()
                .is_none_or(|place| self.holds_one_that_no_other_joins(place))
    }

    fn holds_one_that_no_other_joins(&self, place: Place) -> bool {
        self.row(place.row)
            .and_then(|row| row.cell(place.column))
            .is_some_and(|cell| {
                cell.is_a_letter_alone()
                    || cell.further_points() == 0
                        && cell
                            .character()
                            .and_then(cells_of_one_that_no_other_joins)
                            .is_some()
            })
    }

    fn cells_to_write_over(&self, most: usize) -> Span {
        let Place { row, column } = self.cursor.place;
        let most = u16::try_from(most).unwrap_or(u16::MAX);
        let asked = Span {
            first: column,
            end: column.saturating_add(most).min(self.size.columns),
        };
        let count = self
            .row(row)
            .map_or(0, |row| row.count_of_cells_that_split_no_character(asked));
        Span {
            first: column,
            end: column + count,
        }
    }

    fn leave_the_row_above_a_change_at(&mut self, column: u16) {
        if column == 0 && !self.cursor.came_into_the_row_by_the_wrap {
            self.end_the_row_above(self.cursor.place.row);
        }
    }

    fn number_that_the_look_has(&mut self) -> Option<LookNumber> {
        if let Some(number) = self.pen.number() {
            return Some(number);
        }
        let number = self.looks.number_that_stands_for(self.pen.look())?;
        self.pen.keep_the_number(number);
        Some(number)
    }
}
