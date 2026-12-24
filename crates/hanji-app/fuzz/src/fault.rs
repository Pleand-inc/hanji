use std::fmt;
use std::io;
use std::str::Utf8Error;

use hanji_lisp::{Failure, Kind, Limits, NotALanguage, Spent};

#[derive(Debug)]
pub enum Fault {
    NoLanguage(NotALanguage),
    Broken(&'static str),
    NotText(Utf8Error),
    NotStartedAgain(io::Error),
    NotReadAgain(Box<Failure>),
    Internal(Box<Failure>),
    PastALimit { spent: Spent, limits: Limits },
    StandsStill(Spent),
    InAProgram { program: String, fault: Box<Fault> },
}

impl fmt::Display for Fault {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoLanguage(cause) => write!(out, "the app has no language: {cause}"),
            Self::Broken(condition) => write!(out, "it does not hold that {condition}"),
            Self::NotText(cause) => write!(out, "a paste is no text: {cause}"),
            Self::NotStartedAgain(cause) => {
                write!(out, "the target was not started again: {cause}")
            }
            Self::NotReadAgain(failure) => {
                write!(out, "a formatted text is not read again: {failure}")
            }
            Self::Internal(failure) => write!(out, "an internal failure: {failure}"),
            Self::PastALimit { spent, limits } => {
                write!(out, "an evaluation spent {spent:?} of {limits:?}")
            }
            Self::StandsStill(spent) => {
                write!(out, "an evaluation paused without a step at {spent:?}")
            }
            Self::InAProgram { program, fault } => write!(out, "{fault}, in\n{program}"),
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

pub fn demand_not_internal(failure: Failure) -> Result<(), Fault> {
    if failure.kind == Kind::Internal {
        Err(Fault::Internal(Box::new(failure)))
    } else {
        Ok(())
    }
}
