use std::fmt;
use std::str::Utf8Error;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Fault {
    Length(u32),
    UnknownKind(u8),
    EndsEarly,
    GoesOn(usize),
    NotAValue(u8),
    NotFinite,
    NotText(Utf8Error),
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length(length) => write!(formatter, "{length} is no length of a message"),
            Self::UnknownKind(kind) => write!(formatter, "{kind} is no kind of a message"),
            Self::EndsEarly => formatter.write_str("the message ends before its last field"),
            Self::GoesOn(count) => write!(formatter, "{count} bytes follow the last field"),
            Self::NotAValue(byte) => write!(formatter, "{byte} stands for nothing in its field"),
            Self::NotFinite => formatter.write_str("a length is no finite number"),
            Self::NotText(cause) => write!(formatter, "a text is not UTF-8: {cause}"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotWritten {
    TooManyEntries(usize),
    TextTooLong(usize),
    MessageTooLong(usize),
}

impl fmt::Display for NotWritten {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyEntries(count) => {
                write!(formatter, "{count} entries are more than a list holds")
            }
            Self::TextTooLong(length) => {
                write!(
                    formatter,
                    "a text of {length} bytes is longer than its field"
                )
            }
            Self::MessageTooLong(length) => {
                write!(formatter, "{length} bytes are more than a message holds")
            }
        }
    }
}
