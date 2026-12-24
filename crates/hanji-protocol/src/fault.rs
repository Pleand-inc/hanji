use std::fmt;
use std::str::Utf8Error;

use crate::closing::Reason;
use crate::kind::KindFromViewer;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Fault {
    Size(u32),
    UnknownKind(u8),
    OfAnotherPurpose(KindFromViewer),
    Body(postcard::Error),
    CutShort,
    LeftOver(usize),
    NotAValue(u8),
    NotText(Utf8Error),
    LowestAboveHighest,
    TooManyArguments(usize),
}

impl Fault {
    #[must_use]
    pub const fn reason(&self) -> Reason {
        match self {
            Self::Size(_) => Reason::MessageSize,
            Self::UnknownKind(_)
            | Self::OfAnotherPurpose(_)
            | Self::Body(_)
            | Self::CutShort
            | Self::LeftOver(_)
            | Self::NotAValue(_)
            | Self::NotText(_)
            | Self::LowestAboveHighest
            | Self::TooManyArguments(_) => Reason::MessageMalformed,
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Size(length) => write!(formatter, "{length} is no length of a message"),
            Self::UnknownKind(kind) => write!(formatter, "{kind} is no kind of a message here"),
            Self::OfAnotherPurpose(kind) => {
                write!(
                    formatter,
                    "the connection takes no message of the kind {kind:?}"
                )
            }
            Self::Body(cause) => {
                write!(formatter, "the body has not the form of its kind: {cause}")
            }
            Self::CutShort => formatter.write_str("the body ends before its last field"),
            Self::LeftOver(count) => write!(formatter, "{count} bytes follow the last field"),
            Self::NotAValue(byte) => write!(formatter, "{byte} stands for nothing in its field"),
            Self::NotText(cause) => write!(formatter, "a version is no text: {cause}"),
            Self::LowestAboveHighest => {
                formatter.write_str("the lowest version is above the highest")
            }
            Self::TooManyArguments(count) => {
                write!(formatter, "{count} arguments are more than a command takes")
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NotWritten {
    TooLong(usize),
    VersionTooLong(usize),
    Body(postcard::Error),
}

impl fmt::Display for NotWritten {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLong(length) => {
                write!(formatter, "{length} bytes are more than a message holds")
            }
            Self::VersionTooLong(length) => {
                write!(
                    formatter,
                    "a version of {length} bytes is longer than its field"
                )
            }
            Self::Body(cause) => write!(formatter, "the body was not written: {cause}"),
        }
    }
}
