use std::fmt;
use std::io;
use std::process::ExitStatus;

use hanji_engine::terminal;

#[derive(Debug)]
pub enum Failure {
    WordsNotUnderstood,
    NoPair(io::Error),
    Engine(terminal::Failure),
    NoTerminal(io::Error),
    ProgramNotRun(io::Error),
    ProgramNotWatched(io::Error),
    ProgramFailed(ExitStatus),
    ProgramDidNotEnd,
    ProgramNotStopped(io::Error),
    NoWait(io::Error),
    KeysNotRead(io::Error),
    InputNotWritten(io::Error),
    OutputNotWritten(io::Error),
    ScreenNotShown(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WordsNotUnderstood => {
                formatter.write_str("usage: record <columns> <rows> <output> <program> [arguments]")
            }
            Self::NoPair(cause) => write!(formatter, "no pseudo-terminal was opened: {cause}"),
            Self::Engine(cause) => write!(formatter, "the engine failed: {cause}"),
            Self::NoTerminal(cause) => write!(formatter, "the terminal was not taken: {cause}"),
            Self::ProgramNotRun(cause) => write!(formatter, "the program was not run: {cause}"),
            Self::ProgramNotWatched(cause) => {
                write!(formatter, "the end of the program was not read: {cause}")
            }
            Self::ProgramFailed(status) => write!(formatter, "the program ended with {status}"),
            Self::ProgramDidNotEnd => {
                formatter.write_str("the program was stopped, since it did not end after its keys")
            }
            Self::ProgramNotStopped(cause) => {
                write!(formatter, "the program was not stopped: {cause}")
            }
            Self::NoWait(cause) => write!(formatter, "the wait failed: {cause}"),
            Self::KeysNotRead(cause) => write!(formatter, "the keys were not read: {cause}"),
            Self::InputNotWritten(cause) => {
                write!(formatter, "the program was not given its input: {cause}")
            }
            Self::OutputNotWritten(cause) => write!(formatter, "the output was not kept: {cause}"),
            Self::ScreenNotShown(cause) => write!(formatter, "the screen was not told: {cause}"),
        }
    }
}
