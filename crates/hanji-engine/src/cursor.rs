use crate::character_sets::CharacterSets;
use crate::look::Look;
use crate::place::Place;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Stand {
    #[default]
    BeforeTheNextCharacter,
    OnTheCharacterInTheLastColumn,
    WrapPending,
}

impl Stand {
    pub fn carried_to(self, column: u16, last_column: u16) -> (u16, Self) {
        if column == last_column {
            (column, self)
        } else {
            let goes_behind_its_cell = u16::from(self == Self::WrapPending);
            (column + goes_behind_its_cell, Self::BeforeTheNextCharacter)
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Cursor {
    pub place: Place,
    pub stand: Stand,
    pub came_into_the_row_by_the_wrap: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct SavedCursor {
    pub place: Place,
    pub stand: Stand,
    pub came_into_the_row_by_the_wrap: bool,
    pub look: Look,
    pub sets: CharacterSets,
    pub places_count_from_the_margins: bool,
}

impl SavedCursor {
    pub fn moved_to(self, cursor: Cursor) -> Self {
        Self {
            place: cursor.place,
            stand: cursor.stand,
            came_into_the_row_by_the_wrap: cursor.came_into_the_row_by_the_wrap,
            ..self
        }
    }
}
