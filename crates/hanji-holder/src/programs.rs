mod environment;
mod failure;
mod handing_on;
pub mod helper;
mod named;
mod open_files;
mod order;
mod pair;
mod person;
mod run;
mod secret;
mod signals;
mod table;
mod waiting_input;
mod wanted;

pub use environment::{AGENT_SECRET, Variables};
pub use failure::{Failure, Reason};
pub use handing_on::WrittenPrograms;
pub use open_files::{MOST_OPEN_FILES, OpenFiles};
pub use order::{Outcome, Report};
pub use person::Person;
pub use run::End;
pub use table::{
    Answer, Begun, EndedProcess, Happened, InputRefusal, Programs, RunNumber, Settings, Wait,
};
pub use wanted::{Command, Room, StartRequest, TerminalNumber, Wanted};

pub use crate::rules::MOST_WAITING_INPUT;
