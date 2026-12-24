use std::fmt;

use hanji_engine::terminal::Failure;
use hanji_engine_reference::conditions::BrokenCondition;

#[derive(Debug)]
pub enum Fault {
    Broken(BrokenCondition),
    NotAlike(&'static str),
    CallFailed(Failure),
}

impl fmt::Display for Fault {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Broken(condition) => write!(out, "a condition is broken: {condition}"),
            Self::NotAlike(what) => {
                write!(out, "two engines that have to be alike differ in {what}")
            }
            Self::CallFailed(cause) => write!(out, "a call failed: {cause}"),
        }
    }
}

pub fn demand_unbroken(broken: Option<BrokenCondition>) -> Result<(), Fault> {
    broken.map_or(Ok(()), |condition| Err(Fault::Broken(condition)))
}

pub fn demand_alike(difference: Option<&'static str>) -> Result<(), Fault> {
    difference.map_or(Ok(()), |what| Err(Fault::NotAlike(what)))
}
