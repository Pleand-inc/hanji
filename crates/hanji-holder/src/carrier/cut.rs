use std::fmt;
use std::io::{self, ErrorKind};

use tungstenite::Error;
use tungstenite::protocol::CloseFrame;

use super::place::HEADER_OF_A_REFUSAL;

const REPLACED: &str = "replaced";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    GroupNotAdmitted,
    NotProven,
    NotAMember,
    TooManyAttempts,
    FrameTooLarge,
    TooManyFrames,
    NoSuchCode,
    RoomInUse,
    OtherEndLeft,
    CodeExpired,
    PairingBroken,
    FrameNotValid,
    RequestNotValid,
}

impl Refusal {
    pub const ALL: [Self; 13] = [
        Self::GroupNotAdmitted,
        Self::NotProven,
        Self::NotAMember,
        Self::TooManyAttempts,
        Self::FrameTooLarge,
        Self::TooManyFrames,
        Self::NoSuchCode,
        Self::RoomInUse,
        Self::OtherEndLeft,
        Self::CodeExpired,
        Self::PairingBroken,
        Self::FrameNotValid,
        Self::RequestNotValid,
    ];

    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::GroupNotAdmitted => "group not admitted",
            Self::NotProven => "not proven",
            Self::NotAMember => "not a member",
            Self::TooManyAttempts => "too many attempts",
            Self::FrameTooLarge => "frame too large",
            Self::TooManyFrames => "too many frames",
            Self::NoSuchCode => "no such code",
            Self::RoomInUse => "room in use",
            Self::OtherEndLeft => "other end left",
            Self::CodeExpired => "code expired",
            Self::PairingBroken => "pairing broken",
            Self::FrameNotValid => "frame not valid",
            Self::RequestNotValid => "request not valid",
        }
    }

    fn told_by(words: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|refusal| refusal.words() == words)
    }
}

#[derive(Debug)]
pub enum Cut {
    NotStarted(io::Error),
    NameNotFound(io::Error),
    NotReached(io::Error),
    NotAnswered,
    NotVerified(rustls::Error),
    NotAsExpected(Error),
    Refused(Refusal),
    Replaced,
    Closed(Option<u16>),
    Broken(Error),
    Silent,
    Slept,
}

impl Cut {
    pub(super) fn of_the_line(cause: io::Error) -> Self {
        if [ErrorKind::TimedOut, ErrorKind::WouldBlock].contains(&cause.kind()) {
            Self::NotAnswered
        } else {
            Self::Broken(cause.into())
        }
    }

    pub(super) fn of_the_upgrade(cause: Error) -> Self {
        match cause {
            Error::Io(cause) => Self::of_the_line(cause),
            Error::Http(answer) => answer
                .headers()
                .get(HEADER_OF_A_REFUSAL)
                .and_then(|words| Refusal::told_by(words.to_str().unwrap_or_default()))
                .map_or_else(|| Self::NotAsExpected(Error::Http(answer)), Self::Refused),
            Error::ConnectionClosed
            | Error::AlreadyClosed
            | Error::Tls(_)
            | Error::Capacity(_)
            | Error::Protocol(_)
            | Error::WriteBufferFull(_)
            | Error::Utf8(_)
            | Error::AttackAttempt
            | Error::Url(_)
            | Error::HttpFormat(_) => Self::NotAsExpected(cause),
        }
    }

    pub(super) fn told_by(close: Option<&CloseFrame>) -> Self {
        let Some(close) = close else {
            return Self::Closed(None);
        };
        if close.reason.as_str() == REPLACED {
            return Self::Replaced;
        }
        Refusal::told_by(close.reason.as_str())
            .map_or_else(|| Self::Closed(Some(close.code.into())), Self::Refused)
    }
}

impl fmt::Display for Cut {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotStarted(cause) => write!(formatter, "the attempt was not started: {cause}"),
            Self::NameNotFound(cause) => {
                write!(formatter, "the name of the relay was not found: {cause}")
            }
            Self::NotReached(cause) => write!(formatter, "the relay was not reached: {cause}"),
            Self::NotAnswered => formatter.write_str("the relay did not answer"),
            Self::NotVerified(cause) => {
                write!(formatter, "the relay could not be verified: {cause}")
            }
            Self::NotAsExpected(cause) => {
                write!(formatter, "the relay did not answer as expected: {cause}")
            }
            Self::Refused(refusal) => formatter.write_str(refusal.words()),
            Self::Replaced => formatter.write_str(REPLACED),
            Self::Closed(None) => formatter.write_str("the relay closed the connection"),
            Self::Closed(Some(code)) => {
                write!(formatter, "the relay closed the connection with {code}")
            }
            Self::Broken(cause) => write!(formatter, "the connection broke: {cause}"),
            Self::Silent => formatter.write_str("the relay went silent"),
            Self::Slept => formatter.write_str("the computer slept"),
        }
    }
}
