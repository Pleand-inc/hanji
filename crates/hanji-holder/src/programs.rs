mod environment;
mod failure;
mod handing_on;
pub mod helper;
mod named;
mod order;
mod run;
mod secret;
mod table;
mod waiting_input;
mod wanted;

pub use hanji_system::{End, OpenFiles, Person};

pub use environment::{AGENT_SECRET, Variables};
pub use failure::{Failure, Reason};
pub use handing_on::WrittenPrograms;
pub use order::{Outcome, Report};
pub use table::{
    Answer, Begun, EndedProcess, Happened, InputRefusal, MOST_OPEN_FILES, Programs, RunNumber,
    Settings, Wait,
};
pub use wanted::{Command, Room, StartRequest, TerminalNumber, Wanted};

pub use crate::rules::MOST_WAITING_INPUT;
