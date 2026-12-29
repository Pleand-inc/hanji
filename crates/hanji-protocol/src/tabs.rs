use serde::{Deserialize, Serialize};

use crate::body::{borrowed_text_at_the_start, field_at_the_start, read};
use crate::fault::Fault;
use crate::numbers::{RequestNumber, Room, TabNumber, TerminalNumber};

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Tab {
    pub number: TabNumber,
    pub name: String,
    pub place: String,
    pub folder: String,
    pub agent: TerminalNumber,
    pub drawer: Option<TerminalNumber>,
    pub drawer_is_open: bool,
    pub last_report_was_seen: bool,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Command {
    pub program: String,
    pub arguments: Vec<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Opening {
    pub folder: String,
    pub start: Command,
    pub resume: Option<Command>,
    pub room: Room,
    pub only_when_there_is_none: bool,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum TabChange {
    Open(Opening),
    Close { tab: TabNumber, is_confirmed: bool },
    Move { tab: TabNumber, place_from_1: u32 },
    Name { tab: TabNumber, name: String },
    OpenDrawer { tab: TabNumber, room: Room },
    CloseDrawer { tab: TabNumber },
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ChangeTabs {
    pub request: RequestNumber,
    pub change: TabChange,
}

pub const MOST_ARGUMENTS_OF_A_COMMAND: usize = 1_024;

const NUMBER_OF_THE_CHANGE_THAT_OPENS: u32 = 0;

fn what_follows_a_bounded_command(bytes: &[u8]) -> Result<&[u8], Fault> {
    let (_, rest) = borrowed_text_at_the_start(bytes)?;
    let (count, mut rest) = field_at_the_start(rest)?;
    if count > MOST_ARGUMENTS_OF_A_COMMAND {
        return Err(Fault::TooManyArguments(count));
    }
    for _ in 0..count {
        (_, rest) = borrowed_text_at_the_start(rest)?;
    }
    Ok(rest)
}

fn has_bounded_commands(body: &[u8]) -> Result<(), Fault> {
    let ((_, change), rest) = field_at_the_start::<(RequestNumber, u32)>(body)?;
    if change != NUMBER_OF_THE_CHANGE_THAT_OPENS {
        return Ok(());
    }
    let (_, rest) = borrowed_text_at_the_start(rest)?;
    let rest = what_follows_a_bounded_command(rest)?;
    let (has_a_resume_command, rest) = field_at_the_start(rest)?;
    if has_a_resume_command {
        what_follows_a_bounded_command(rest)?;
    }
    Ok(())
}

impl ChangeTabs {
    pub(crate) fn read(body: &[u8]) -> Result<Self, Fault> {
        has_bounded_commands(body)?;
        read(body)
    }
}
