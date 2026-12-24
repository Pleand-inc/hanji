use std::array::TryFromSliceError;
use std::fmt;
use std::io;
use std::num::TryFromIntError;
use std::process::ExitStatus;

#[derive(Debug)]
pub enum Failure {
    FieldTooLong(TryFromIntError),
    NotStarted(io::Error),
    NotInTime,
    CutShort(io::Error),
    EndedWithoutAnAnswer(ExitStatus),
    NotUnderstood(String),
    NoSecureEnclave,
    NotMade(String),
    NotRestored(String),
    NotConfirmed(String),
    NotSigned(String),
    NotWritten(String),
    NoKeyInTheAnswer,
    OfAnotherLength(TryFromSliceError),
    NeitherYesNorNo(u8),
}

impl Failure {
    pub(super) fn told_by(status: ExitStatus, words: String) -> Self {
        match status.code() {
            Some(10) => Self::NotUnderstood(words),
            Some(11) => Self::NoSecureEnclave,
            Some(12) => Self::NotMade(words),
            Some(13) => Self::NotRestored(words),
            Some(14) => Self::NotConfirmed(words),
            Some(15) => Self::NotSigned(words),
            Some(16) => Self::NotWritten(words),
            Some(_) | None => Self::EndedWithoutAnAnswer(status),
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FieldTooLong(cause) => write!(formatter, "a field is too long: {cause}"),
            Self::NotStarted(cause) => {
                write!(
                    formatter,
                    "the program of the enclave was not started: {cause}"
                )
            }
            Self::NotInTime => formatter.write_str("the enclave did not answer in time"),
            Self::CutShort(cause) => {
                write!(formatter, "the program of the enclave was cut off: {cause}")
            }
            Self::EndedWithoutAnAnswer(status) => {
                write!(
                    formatter,
                    "the program of the enclave ended without an answer: {status}"
                )
            }
            Self::NotUnderstood(words) => {
                write!(formatter, "the request was not understood: {words}")
            }
            Self::NoSecureEnclave => formatter.write_str("no secure enclave"),
            Self::NotMade(words) => write!(formatter, "the key was not made: {words}"),
            Self::NotRestored(words) => write!(formatter, "the key was not restored: {words}"),
            Self::NotConfirmed(words) => {
                write!(formatter, "nobody confirmed the question: {words}")
            }
            Self::NotSigned(words) => write!(formatter, "the enclave did not sign: {words}"),
            Self::NotWritten(words) => write!(formatter, "the answer was not written: {words}"),
            Self::NoKeyInTheAnswer => formatter.write_str("the answer holds no key"),
            Self::OfAnotherLength(cause) => {
                write!(formatter, "the answer has another length: {cause}")
            }
            Self::NeitherYesNorNo(byte) => {
                write!(formatter, "the answer {byte} is neither yes nor no")
            }
        }
    }
}
