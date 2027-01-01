use hanji_configuration::pipe::told::{Key, Modifier};
use hanji_protocol::numbers::TabNumber;

use crate::keys::table::{CODE_OF_ENTER, CODE_OF_ESCAPE, CODE_OF_THE_ENTER_OF_THE_KEYPAD};
use crate::text_field::{PartsOfTheField, Room, TextField};

const ROOM_OF_A_NAME: Room = Room {
    characters: 80,
    bytes: 1_024,
};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FieldStep {
    StaysOpen,
    Closes,
    Saves(String),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NameField {
    pub tab: TabNumber,
    name_at_the_start: String,
    pub field: TextField,
}

impl NameField {
    #[must_use]
    pub fn of(tab: TabNumber, name: &str) -> Self {
        Self {
            tab,
            name_at_the_start: name.to_owned(),
            field: TextField::with_all_selected(name, ROOM_OF_A_NAME),
        }
    }

    #[must_use]
    pub fn text(&self) -> &str {
        self.field.text()
    }

    #[must_use]
    pub fn parts(&self) -> PartsOfTheField {
        self.field.parts()
    }

    fn end(&self) -> FieldStep {
        if self.text() == self.name_at_the_start {
            FieldStep::Closes
        } else {
            FieldStep::Saves(self.text().to_owned())
        }
    }

    #[must_use]
    pub fn step_at(&self, key: &Key) -> FieldStep {
        let is_held = |modifier| key.modifiers.hold(modifier);
        match key.code {
            CODE_OF_ENTER | CODE_OF_THE_ENTER_OF_THE_KEYPAD
                if !is_held(Modifier::Command) && !is_held(Modifier::Option) =>
            {
                self.end()
            }
            CODE_OF_ESCAPE => FieldStep::Closes,
            _ => FieldStep::StaysOpen,
        }
    }
}
