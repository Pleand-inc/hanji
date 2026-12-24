use std::fmt;
use std::io;

#[derive(Debug)]
pub enum Failure {
    NotWritten(io::Error),
    NotText(serde_json::Error),
    TooLate,
    PerhapsWritten(io::Error),
    InTheWay(io::Error),
    TooMuchWaits,
    ThreadEnded,
    NotEndedInTime,
}

impl Failure {
    #[must_use]
    pub fn of_the_system(&self) -> Option<&io::Error> {
        match self {
            Self::NotWritten(cause) | Self::PerhapsWritten(cause) | Self::InTheWay(cause) => {
                Some(cause)
            }
            Self::NotText(_)
            | Self::TooLate
            | Self::TooMuchWaits
            | Self::ThreadEnded
            | Self::NotEndedInTime => None,
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotWritten(cause) => write!(formatter, "the file was not written: {cause}"),
            Self::NotText(cause) => write!(formatter, "the records were not made a text: {cause}"),
            Self::TooLate => formatter.write_str("the file was written too late to take its place"),
            Self::PerhapsWritten(cause) => {
                write!(formatter, "the file may be lost with the power: {cause}")
            }
            Self::InTheWay(cause) => {
                write!(
                    formatter,
                    "records that cannot be read are in the way: {cause}"
                )
            }
            Self::TooMuchWaits => formatter.write_str("too much waits for the disk"),
            Self::ThreadEnded => formatter.write_str("the thread for the disk has ended"),
            Self::NotEndedInTime => {
                formatter.write_str("the thread for the disk did not end in time")
            }
        }
    }
}
