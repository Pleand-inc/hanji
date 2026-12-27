use std::fmt;
use std::io::{self, ErrorKind};

use crate::system::tells_that_the_system_has_no_more;

#[derive(Debug)]
pub enum Failure {
    HeldByAnother,
    PathTooLong(usize),
    NoMoreOfTheSystem(io::Error),
    Refused(io::Error),
}

#[derive(Debug)]
pub enum FolderFailure {
    NotOwned,
    NotAFolder,
    Refused(io::Error),
}

impl Failure {
    #[must_use]
    pub fn of_the_system(&self) -> Option<&io::Error> {
        match self {
            Self::NoMoreOfTheSystem(cause) | Self::Refused(cause) => Some(cause),
            Self::HeldByAnother | Self::PathTooLong(_) => None,
        }
    }
}

impl From<io::Error> for Failure {
    fn from(cause: io::Error) -> Self {
        if tells_that_the_system_has_no_more(&cause) {
            Self::NoMoreOfTheSystem(cause)
        } else {
            Self::Refused(cause)
        }
    }
}

impl From<Failure> for io::Error {
    fn from(failure: Failure) -> Self {
        let text = failure.to_string();
        match failure {
            Failure::HeldByAnother => Self::new(ErrorKind::ResourceBusy, text),
            Failure::PathTooLong(_) => Self::new(ErrorKind::InvalidInput, text),
            Failure::NoMoreOfTheSystem(cause) | Failure::Refused(cause) => cause,
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HeldByAnother => formatter.write_str("another program holds it"),
            Self::PathTooLong(length) => write!(formatter, "the path has {length} bytes"),
            Self::NoMoreOfTheSystem(cause) | Self::Refused(cause) => write!(formatter, "{cause}"),
        }
    }
}

impl fmt::Display for FolderFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotOwned => formatter.write_str("folder-not-owned"),
            Self::NotAFolder => formatter.write_str("no folder is at the place of the folder"),
            Self::Refused(cause) => write!(formatter, "the folder was refused: {cause}"),
        }
    }
}
