use serde::{Deserialize, Serialize};

use crate::fault::NotWritten;
use crate::numbers::{Numbering, RequestNumber, SequenceNumber, Size, TerminalNumber};
use crate::parts::{MOST_BYTES_OF_A_ROW, in_parts};
use crate::row::Row;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ScreenInUse {
    Main {
        number_of_the_oldest_row: u64,
        number_of_the_first_row: u64,
    },
    Alternate,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum CursorShape {
    #[default]
    OfTheViewer,
    Block,
    Underline,
    Bar,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Cursor {
    pub row: u16,
    pub column: u16,
    pub is_shown: bool,
    pub shape: CursorShape,
    pub blinks: Option<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    CursorKeysInTheApplicationForm,
    KeypadInTheApplicationForm,
    MouseInTheSgrForm,
    WheelSendsCursorKeys,
    FocusIsReported,
    PasteIsMarked,
}

impl Mode {
    const fn bit(self) -> u8 {
        match self {
            Self::CursorKeysInTheApplicationForm => 1,
            Self::KeypadInTheApplicationForm => 1 << 1,
            Self::MouseInTheSgrForm => 1 << 2,
            Self::WheelSendsCursorKeys => 1 << 3,
            Self::FocusIsReported => 1 << 4,
            Self::PasteIsMarked => 1 << 5,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct SetModes(u8);

impl SetModes {
    #[must_use]
    pub const fn hold(self, mode: Mode) -> bool {
        self.0 & mode.bit() != 0
    }

    #[must_use]
    pub const fn with(self, mode: Mode) -> Self {
        Self(self.0 | mode.bit())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum MouseReports {
    None,
    Presses,
    Drags,
    AllMotion,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Modes {
    pub set: SetModes,
    pub mouse: MouseReports,
    pub level_of_modify_other_keys: u8,
    pub keyboard_flags: u8,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ChangedRow {
    pub place: u16,
    pub row: Row,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Screen {
    pub terminal: TerminalNumber,
    pub sequence: SequenceNumber,
    pub size: Size,
    pub in_use: ScreenInUse,
    pub numbering: Numbering,
    pub cursor: Cursor,
    pub modes: Modes,
    pub rows: Vec<ChangedRow>,
    pub more_follows: bool,
}

impl Screen {
    pub fn in_parts(mut self) -> Result<Vec<Self>, NotWritten> {
        let mut rows = Vec::new();
        for ChangedRow { place, row } in std::mem::take(&mut self.rows) {
            let row = row.with_the_links_that_fit(MOST_BYTES_OF_A_ROW)?;
            rows.push(ChangedRow { place, row });
        }
        let mut parts = Vec::new();
        for rows in in_parts(rows)? {
            parts.push(Self {
                rows,
                more_follows: true,
                ..self.clone()
            });
        }
        if let Some(last) = parts.last_mut() {
            last.more_follows = self.more_follows;
        }
        Ok(parts)
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct History {
    pub request: RequestNumber,
    pub numbering: Numbering,
    pub number_of_the_oldest_row: u64,
    pub number_of_the_first_row: u64,
    pub rows: Vec<Row>,
    pub more_follows: bool,
}

impl History {
    pub fn in_parts(mut self) -> Result<Vec<Self>, NotWritten> {
        let mut rows = Vec::new();
        for row in std::mem::take(&mut self.rows) {
            rows.push(row.with_the_links_that_fit(MOST_BYTES_OF_A_ROW)?);
        }
        let mut parts = Vec::new();
        for rows in in_parts(rows)? {
            let count = u64::try_from(rows.len()).unwrap_or(u64::MAX);
            parts.push(Self {
                rows,
                more_follows: true,
                ..self.clone()
            });
            self.number_of_the_first_row = self.number_of_the_first_row.saturating_add(count);
        }
        if let Some(last) = parts.last_mut() {
            last.more_follows = self.more_follows;
        }
        Ok(parts)
    }
}
