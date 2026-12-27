use std::fmt;
use std::io;

use hanji_system::FolderFailure;

use crate::log::Event;

#[derive(Debug)]
pub enum Failure {
    AnotherHolderRuns,
    SocketPathTooLong(usize),
    Folder(FolderFailure),
    NoLock(io::Error),
    NoSocket(io::Error),
    NoNumber(getrandom::Error),
    NoSignals(hanji_system::Failure),
    NoInput(hanji_system::Failure),
    NoThreadForTheDisk(io::Error),
    NoWait(hanji_system::Failure),
    DiskNotHeard(io::Error),
    NothingHandedOn(io::Error),
    StateNotRead(String),
}

impl Failure {
    pub(super) fn event(&self) -> Option<Event> {
        let refused = |cause: Option<&io::Error>| {
            Some(Event::RequestFailed {
                result: "holder-not-started",
                error: cause.map(Into::into),
            })
        };
        match self {
            Self::AnotherHolderRuns => None,
            Self::SocketPathTooLong(length) => Some(Event::SocketPathTooLong { length: *length }),
            Self::Folder(FolderFailure::NotOwned | FolderFailure::NotAFolder) => {
                Some(Event::FolderNotOwned)
            }
            Self::Folder(FolderFailure::Refused(cause))
            | Self::NoLock(cause)
            | Self::NoSocket(cause)
            | Self::NoThreadForTheDisk(cause)
            | Self::DiskNotHeard(cause)
            | Self::NothingHandedOn(cause) => refused(Some(cause)),
            Self::NoSignals(cause) | Self::NoInput(cause) | Self::NoWait(cause) => {
                refused(cause.of_the_system())
            }
            Self::StateNotRead(_) => Some(Event::RequestFailed {
                result: "state-not-read",
                error: None,
            }),
            Self::NoNumber(_) => refused(None),
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AnotherHolderRuns => formatter.write_str("another holder runs"),
            Self::SocketPathTooLong(length) => {
                write!(formatter, "socket-path-too-long: {length} bytes")
            }
            Self::Folder(cause) => write!(formatter, "{cause}"),
            Self::NoLock(cause) => write!(formatter, "the lock was not taken: {cause}"),
            Self::NoSocket(cause) => write!(formatter, "no socket was made: {cause}"),
            Self::NoNumber(cause) => write!(formatter, "no number was drawn: {cause}"),
            Self::NoSignals(cause) => write!(formatter, "the signals are not heard: {cause}"),
            Self::NoInput(cause) => {
                write!(formatter, "the standard input was not taken: {cause}")
            }
            Self::NoThreadForTheDisk(cause) => {
                write!(
                    formatter,
                    "the thread for the disk was not started: {cause}"
                )
            }
            Self::NoWait(cause) => write!(formatter, "the wait failed: {cause}"),
            Self::DiskNotHeard(cause) => {
                write!(formatter, "the thread for the disk is not heard: {cause}")
            }
            Self::NothingHandedOn(cause) => {
                write!(formatter, "nothing was handed on: {cause}")
            }
            Self::StateNotRead(cause) => write!(formatter, "the state was not read: {cause}"),
        }
    }
}
