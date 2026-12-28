#[cfg(windows)]
mod beginning_at_once;
#[cfg(unix)]
mod beginning_with_the_helper;
mod environment;
#[cfg(unix)]
mod environment_of_a_login;
mod failure;
#[cfg(unix)]
mod handing_on;
#[cfg(unix)]
pub mod helper;
mod named;
#[cfg(windows)]
mod names_for_wsl;
#[cfg(unix)]
mod order;
mod report;
mod run;
#[cfg(unix)]
mod search;
#[cfg(unix)]
mod secret;
mod table;
mod waiting_input;
mod wanted;

pub use hanji_system::{End, OpenFiles, Person};

pub use environment::{AGENT_SECRET, Variables};
pub use failure::{Failure, Reason};
#[cfg(unix)]
pub use handing_on::WrittenPrograms;
pub use report::{Outcome, Report};
pub use table::{
    Answer, Begun, EndedProcess, Happened, InputRefusal, MOST_OPEN_FILES, Programs, RunNumber,
    Settings, Wait,
};
pub use wanted::{Command, Room, StartRequest, TerminalNumber, Wanted};

pub use crate::rules::MOST_WAITING_INPUT;
