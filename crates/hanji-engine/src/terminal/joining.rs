use std::cmp::Ordering;

use super::{Kind, LastCharacter, Look, Place, Points, Span, Terminal};
use crate::cursor::Stand;
use crate::points::MOST_POINTS;
use crate::unicode::{cells_alone, cells_of, cells_set_by, joins, takes_a_selector};

const SELECTORS: [char; 2] = ['\u{FE0E}', '\u{FE0F}'];
const LETTER_THAT_ONLY_MARKS_JOIN: char = 'a';
const SYLLABLE_THAT_MARKS_AND_LATER_LETTERS_JOIN: char = '가';

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Joining {
    #[default]
    IntoClusters,
    Off,
}

impl Terminal {
    pub(super) fn set_the_joining(&mut self, on: bool) {
        self.joining = if on {
            Joining::IntoClusters
        } else {
            Joining::Off
        };
    }

    pub(super) fn join_or_write(&mut self, character: char) {
        let before = self.place_of_the_character_before_the_cursor();
        if self.belongs_to_the_character_at(before, character) {
            if let Some(place) = before {
                self.join(place, character);
            }
        } else if cells_alone(character) > 0 {
            self.write(&[character], cells_of(&[character]));
        }
    }

    fn belongs_to_the_character_at(&self, before: Option<Place>, character: char) -> bool {
        match self.joining {
            Joining::IntoClusters => before.map_or_else(
                || joins(&[LETTER_THAT_ONLY_MARKS_JOIN], character),
                |place| joins(self.points_to_join_at(place).as_slice(), character),
            ),
            Joining::Off => {
                cells_alone(character) == 0
                    && joins(&[SYLLABLE_THAT_MARKS_AND_LATER_LETTERS_JOIN], character)
            }
        }
    }

    fn points_at(&self, place: Place) -> Points {
        self.row(place.row)
            .map_or_else(Points::default, |row| row.points_at(place.column))
    }

    fn points_to_join_at(&self, place: Place) -> Points {
        let standing = self.points_at(place);
        self.last_character
            .filter(|last| last.lacks_points)
            .map(|last| last.points)
            .filter(|points| points.as_slice().starts_with(standing.as_slice()))
            .unwrap_or(standing)
    }

    pub(super) fn forget_the_points_that_are_lacked(&mut self) {
        if let Some(last) = &mut self.last_character {
            last.lacks_points = false;
        }
    }

    fn join(&mut self, place: Place, character: char) {
        let Some(standing) = self.cell(place) else {
            return;
        };
        let mut points = self.points_to_join_at(place);
        let is_dropped = match self.joining {
            Joining::IntoClusters => is_a_selector_without_a_base(points, character),
            Joining::Off => false,
        };
        if is_dropped || points.as_slice().len() == MOST_POINTS {
            return;
        }
        let held = if standing.kind == Kind::FirstOfTwo {
            2
        } else {
            1
        };
        let cells = match (self.joining, points.as_slice().last()) {
            (Joining::IntoClusters, Some(last)) => cells_set_by((*last, character)).unwrap_or(held),
            (Joining::IntoClusters, None) | (Joining::Off, _) => held,
        };
        points.push(character);
        let joined = LastCharacter {
            points,
            cells,
            lacks_points: false,
        };
        if cells > held && place.column == self.size.last_column() {
            self.move_to_the_next_row(joined, standing.look);
            return;
        }
        let missing = points
            .as_slice()
            .get(standing.points.as_slice().len()..)
            .unwrap_or_default();
        let lacks_points = !self.add_further_points(place.column, missing);
        match cells.cmp(&held) {
            Ordering::Less => self.narrow_the_character_at(place.column),
            Ordering::Equal => {}
            Ordering::Greater => self.widen_the_character_at(place.column),
        }
        self.last_character = Some(LastCharacter {
            lacks_points,
            ..joined
        });
    }

    fn move_to_the_next_row(&mut self, character: LastCharacter, look: Look) {
        if !self.modes.wraps {
            return;
        }
        let link = self.link_at(self.cursor.place);
        self.cursor.stand = Stand::BeforeTheNextCharacter;
        if self.make_room_for(character.cells) {
            let look = self.number_kept_for(look).unwrap_or_default();
            let place = self.cursor.place;
            self.put_at_the_cursor(character, look);
            self.give_a_link_to(place, link);
        }
    }

    fn widen_the_character_at(&mut self, column: u16) {
        let second_cell = Span {
            first: column + 1,
            end: column + 2,
        };
        if self.modes.inserts {
            self.insert_cells(second_cell);
        } else {
            self.empty_cells(second_cell);
        }
        let row = self.cursor.place.row;
        if let Some(row) = self.row_to_change(row) {
            row.widen(column);
        }
        self.go_behind_a_character_that_ends_at(second_cell.end);
    }

    fn narrow_the_character_at(&mut self, column: u16) {
        let row = self.cursor.place.row;
        if let Some(row) = self.row_to_change(row) {
            row.narrow(column);
        }
        if column == 0 {
            self.make_the_gap_above_a_cell_of_its_line(row);
        }
        self.go_to_column(column + 1);
    }
}

fn is_a_selector_without_a_base(points: Points, character: char) -> bool {
    SELECTORS.contains(&character)
        && !points
            .as_slice()
            .last()
            .is_some_and(|base| takes_a_selector(*base))
}
