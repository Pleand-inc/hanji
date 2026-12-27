use crate::holder::installation::{Failure, Installation};
use crate::without_a_holder::Reason;

#[derive(Debug)]
pub enum Starting {
    NotYet,
    WasAskedFor,
}

fn reason_of(failure: &Failure) -> Reason {
    match failure {
        Failure::ProgramMissing => Reason::ProgramMissing,
        Failure::NoPlace(_) | Failure::NotStarted(_) | Failure::HolderIsNotReplaced => {
            Reason::HolderNotStarted
        }
    }
}

impl Starting {
    pub fn advance(
        &mut self,
        (installation, _version): (&Installation, &str),
        _is_the_last_look: bool,
    ) -> Result<(), Reason> {
        match self {
            Self::NotYet => {
                *self = Self::WasAskedFor;
                installation.start_the_holder().map_err(|failure| {
                    eprintln!("hanji-app: {failure}");
                    reason_of(&failure)
                })
            }
            Self::WasAskedFor => Ok(()),
        }
    }
}
