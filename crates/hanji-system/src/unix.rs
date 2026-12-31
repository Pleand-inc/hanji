mod bytes;
mod clock;
mod descriptors;
mod endpoint;
mod ends;
pub mod files;
pub mod helper;
mod listener;
mod lock;
mod open_files;
pub mod places;
mod process;
mod pseudo_terminal;
mod user;
mod waiting;
mod wakes;
mod wire;

use std::io;

use rustix::io::Errno;

pub use clock::{local_time, time_awake, time_with_the_sleep};
pub use endpoint::Endpoint;
pub use ends::{ReadingEnd, StandardInput, WritingEnd, take_the_standard_ends};
pub use listener::Listener;
pub use lock::Lock;
pub use process::{Group, Program};
pub use pseudo_terminal::PseudoTerminal;
pub use user::{User, name_of_this_computer};
pub use waiting::{Interests, Ready, Source, Waiting};
pub use wakes::{Waker, Wakes};
pub use wire::Wire;

const WANTS_OF_THE_SYSTEM: [Errno; 4] = [Errno::AGAIN, Errno::MFILE, Errno::NFILE, Errno::NOMEM];

pub fn tells_that_the_system_has_no_more(cause: &io::Error) -> bool {
    Errno::from_io_error(cause).is_some_and(|number| WANTS_OF_THE_SYSTEM.contains(&number))
}
