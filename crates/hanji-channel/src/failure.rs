use hanji_trust::bytes::Unreadable;
use std::fmt;

#[derive(Debug)]
pub enum Failure {
    Noise(snow::Error),
    NoRandomNumbers(getrandom::Error),
    NotWritten(Unreadable),
    NotARoom(u16),
    NotItsTurn,
    NotApprovedInTheRecord,
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Noise(cause) => write!(formatter, "the encryption failed: {cause}"),
            Self::NoRandomNumbers(cause) => {
                write!(formatter, "the system gave no random numbers: {cause}")
            }
            Self::NotWritten(cause) => write!(formatter, "a message was not written: {cause}"),
            Self::NotARoom(number) => write!(formatter, "{number} names no room"),
            Self::NotItsTurn => formatter.write_str("the step before this one is not done"),
            Self::NotApprovedInTheRecord => {
                formatter.write_str("the record holds no approval of the new device")
            }
        }
    }
}
