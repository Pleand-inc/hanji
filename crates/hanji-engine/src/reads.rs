use crate::cursor_look::CursorLook;
use crate::input_modes::InputModes;
use crate::place::Place;
use crate::row::Row;
use crate::size::Size;
use crate::terminal::ScreenInUse;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Numbering(pub u64);

impl Numbering {
    pub(crate) fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

#[derive(Debug)]
pub struct ReadRow {
    pub place: u16,
    pub row: Row,
}

#[derive(Debug)]
pub struct ReadScreen {
    pub number: u64,
    pub size: Size,
    pub screen_in_use: ScreenInUse,
    pub numbering: Numbering,
    pub number_of_the_oldest_row: Option<u64>,
    pub number_of_the_first_row: Option<u64>,
    pub cursor: Place,
    pub cursor_look: CursorLook,
    pub input_modes: InputModes,
    pub keyboard_flags: u8,
    pub rows: Vec<ReadRow>,
}

#[derive(Debug)]
pub struct ReadHistory {
    pub numbering: Numbering,
    pub number_of_the_oldest_row: u64,
    pub count_of_rows: u64,
    pub number_of_the_first_row: u64,
    pub rows: Vec<Row>,
}
