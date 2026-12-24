use std::num::ParseIntError;
use std::{fmt, io};

use hanji_engine::terminal;

#[derive(Debug)]
pub enum Failure {
    Engine(terminal::Failure),
    #[cfg(all(target_os = "macos", feature = "reference"))]
    Reference(libghostty_vt::Error),
    FileNotRead {
        file: String,
        cause: io::Error,
    },
    RecordingNotUnderstood {
        file: String,
        cause: serde_json::Error,
    },
    RecordingMissing(String),
    ProgramNotRun(io::Error),
    ProgramFailed(String),
    NumberNotFound {
        text: String,
        cause: ParseIntError,
    },
    HistoryStoppedGrowing {
        rows: usize,
    },
    UnknownArguments(String),
}

impl fmt::Display for Failure {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Engine(cause) => write!(out, "the engine failed: {cause}"),
            #[cfg(all(target_os = "macos", feature = "reference"))]
            Self::Reference(cause) => write!(out, "the reference failed: {cause}"),
            Self::FileNotRead { file, cause } => write!(out, "{file} was not read: {cause}"),
            Self::RecordingNotUnderstood { file, cause } => {
                write!(out, "{file} has another form: {cause}")
            }
            Self::RecordingMissing(what) => write!(out, "there is no recording of {what}"),
            Self::ProgramNotRun(cause) => write!(out, "a program was not run: {cause}"),
            Self::ProgramFailed(output) => write!(out, "a program failed: {output}"),
            Self::NumberNotFound { text, cause } => write!(out, "{cause} in: {text}"),
            Self::HistoryStoppedGrowing { rows } => {
                write!(out, "the history stopped growing at {rows} rows")
            }
            Self::UnknownArguments(usage) => write!(out, "usage: {usage}"),
        }
    }
}
