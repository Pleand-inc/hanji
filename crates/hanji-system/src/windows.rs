mod apart;
mod clock;
mod command;
mod distribution;
mod endpoint;
mod ends;
pub mod files;
mod frames;
mod keeper;
mod listener;
mod lock;
mod open_files;
pub mod places;
mod process;
mod pseudo_terminal;
mod queues;
mod rights;
mod start_at_the_sign_in;
mod user;
mod waiting;
mod wakes;
mod wire;
mod words_of_wsl;

use std::io;

pub use apart::start_apart;
pub use clock::{local_time, time_awake, time_with_the_sleep};
pub use endpoint::Endpoint;
pub use ends::{ReadingEnd, StandardInput, WritingEnd, take_the_standard_ends};
pub use listener::Listener;
pub use lock::Lock;
pub use process::{Group, Program};
pub use pseudo_terminal::PseudoTerminal;
pub use start_at_the_sign_in::StartAtTheSignIn;
pub use user::{User, name_of_this_computer};
pub use waiting::{Interests, Ready, Source, Waiting};
pub use wakes::{Waker, Wakes};
pub use wire::Wire;

const TOO_MANY_OPEN_FILES: i32 = 4;
const NOT_ENOUGH_MEMORY: i32 = 8;
const OUT_OF_MEMORY: i32 = 14;
const NO_SYSTEM_RESOURCES: i32 = 1_450;
const PAGING_FILE_TOO_SMALL: i32 = 1_455;

const WANTS_OF_THE_SYSTEM: [i32; 5] = [
    TOO_MANY_OPEN_FILES,
    NOT_ENOUGH_MEMORY,
    OUT_OF_MEMORY,
    NO_SYSTEM_RESOURCES,
    PAGING_FILE_TOO_SMALL,
];

pub fn tells_that_the_system_has_no_more(cause: &io::Error) -> bool {
    cause
        .raw_os_error()
        .is_some_and(|number| WANTS_OF_THE_SYSTEM.contains(&number))
}
