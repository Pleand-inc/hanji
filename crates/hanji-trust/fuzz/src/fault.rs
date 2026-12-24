use std::fmt;

use hanji_trust::bytes::Unreadable;

#[derive(Debug)]
pub enum Fault {
    Broken(&'static str),
    NotWritten(Unreadable),
}

impl fmt::Display for Fault {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Broken(condition) => write!(out, "it does not hold that {condition}"),
            Self::NotWritten(cause) => write!(out, "what was read is not written: {cause}"),
        }
    }
}

pub fn demand(holds: bool, condition: &'static str) -> Result<(), Fault> {
    if holds {
        Ok(())
    } else {
        Err(Fault::Broken(condition))
    }
}
