use std::collections::TryReserveError;
use std::fmt;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Refusal {
    NotTaken,
    NoMemory(TryReserveError),
}

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotTaken => formatter.write_str("not-taken"),
            Self::NoMemory(cause) => write!(formatter, "no-memory: {cause}"),
        }
    }
}

impl From<TryReserveError> for Refusal {
    fn from(cause: TryReserveError) -> Self {
        Self::NoMemory(cause)
    }
}
