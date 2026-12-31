use serde::{Deserialize, Serialize};

use crate::body::{read, written};
use crate::fault::{Fault, NotWritten};
use crate::frame::kind_and_body;
use crate::kind::{DEVICE_COMMAND, END_OF_A_COMMAND, LINE_OF_A_COMMAND, PROBLEM_OF_A_COMMAND};

pub const MOST_BYTES_OF_A_COMMAND: usize = 256;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct WayToJoin {
    pub stays_closed: bool,
    pub is_of_an_organization: bool,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum DeviceCommand {
    List,
    CreateGroup,
    Add,
    Join(String, WayToJoin),
    TurnOn,
    TurnOff,
    Reset { loses_its_groups: bool },
}

impl DeviceCommand {
    pub fn read(message: &[u8]) -> Result<Self, Fault> {
        let (kind, body) = kind_and_body(message)?;
        match kind {
            DEVICE_COMMAND => read(body),
            other => Err(Fault::UnknownKind(other)),
        }
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, NotWritten> {
        written(DEVICE_COMMAND, self)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ToCommand {
    Line(String),
    Problem(String),
    End(u8),
}

impl ToCommand {
    pub fn read(message: &[u8]) -> Result<Self, Fault> {
        let (kind, body) = kind_and_body(message)?;
        match kind {
            LINE_OF_A_COMMAND => read(body).map(Self::Line),
            PROBLEM_OF_A_COMMAND => read(body).map(Self::Problem),
            END_OF_A_COMMAND => read(body).map(Self::End),
            other => Err(Fault::UnknownKind(other)),
        }
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, NotWritten> {
        match self {
            Self::Line(text) => written(LINE_OF_A_COMMAND, text),
            Self::Problem(text) => written(PROBLEM_OF_A_COMMAND, text),
            Self::End(status) => written(END_OF_A_COMMAND, status),
        }
    }
}
