use std::fmt;
use std::io;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Reason {
    FolderMissing,
    CommandMissing,
    ShellNotStarted,
    StartTimedOut,
    NoTerminal,
}

impl Reason {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::FolderMissing => "folder-missing",
            Self::CommandMissing => "command-missing",
            Self::ShellNotStarted => "shell-not-started",
            Self::StartTimedOut => "start-timed-out",
            Self::NoTerminal => "no-terminal",
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

#[derive(Debug)]
pub enum Failure {
    TooManyTerminals,
    NoPair(hanji_system::Failure),
    NoSecret(io::Error),
    NoOrder(serde_json::Error),
    NoHelper(hanji_system::Failure),
}

impl Failure {
    #[must_use]
    pub fn reason(&self) -> Reason {
        match self {
            Self::TooManyTerminals
            | Self::NoPair(_)
            | Self::NoSecret(_)
            | Self::NoHelper(hanji_system::Failure::NoMoreOfTheSystem(_)) => Reason::NoTerminal,
            Self::NoOrder(_) | Self::NoHelper(_) => Reason::ShellNotStarted,
        }
    }

    #[must_use]
    pub fn of_the_system(&self) -> Option<&io::Error> {
        match self {
            Self::NoPair(cause) | Self::NoHelper(cause) => cause.of_the_system(),
            Self::NoSecret(cause) => Some(cause),
            Self::TooManyTerminals | Self::NoOrder(_) => None,
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyTerminals => {
                formatter.write_str("the holder has as many terminals as it may have")
            }
            Self::NoPair(cause) => write!(formatter, "no pseudo-terminal was opened: {cause}"),
            Self::NoSecret(cause) => write!(formatter, "no secret was drawn: {cause}"),
            Self::NoOrder(cause) => write!(formatter, "the order was not written: {cause}"),
            Self::NoHelper(cause) => write!(formatter, "the helper was not started: {cause}"),
        }
    }
}
