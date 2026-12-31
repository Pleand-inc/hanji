mod aside;
mod awaited;
pub mod distributions;
mod failure;
mod invocation;
mod local_time;
mod open_files;
mod person;
mod program;
mod received;
mod screen;
mod started;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
use unix as system;
#[cfg(windows)]
use windows as system;

pub use aside::{Aside, Standing};
pub use awaited::Awaited;
pub use failure::{Failure, FolderFailure};
pub use invocation::Invocation;
pub use local_time::LocalTime;
pub use open_files::OpenFiles;
pub use person::Person;
pub use program::{Change, End, Stop, WayToEnd};
pub use received::{Caller, Received};
pub use screen::{Output, Size};
pub use started::Started;
pub use system::{
    Endpoint, Group, Interests, Listener, Lock, Program, PseudoTerminal, ReadingEnd, Ready, Source,
    StandardInput, User, Waiting, Waker, Wakes, Wire, WritingEnd, files, local_time,
    name_of_this_computer, places, take_the_standard_ends, time_awake, time_with_the_sleep,
};
#[cfg(unix)]
pub use unix::helper;
#[cfg(windows)]
pub use windows::{StartAtTheSignIn, start_apart};
