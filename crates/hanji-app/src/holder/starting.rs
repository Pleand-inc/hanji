use std::process::Child;

use crate::holder::installation::{AskedForItsVersion, Failure, Installation, is_switched_off};
use crate::without_a_holder::Reason;

#[derive(Debug)]
pub enum Starting {
    NotYet,
    AsksForTheVersion(AskedForItsVersion),
    Loads(Child),
    StartsWhatIsLoaded(Child),
    WasAskedFor,
}

fn reason_of(failure: &Failure) -> Option<Reason> {
    match failure {
        Failure::ProgramMissing => Some(Reason::ProgramMissing),
        Failure::NotStartedFromHere | Failure::NotPrepared(_) | Failure::NoLaunchctl(_) => None,
    }
}

impl Starting {
    pub fn advance(
        &mut self,
        (installation, version): (&Installation, &str),
        is_the_last_look: bool,
    ) -> Result<(), Reason> {
        let ended = match self {
            Self::NotYet => {
                let asked = installation.ask_for_the_version_in_its_folder();
                return self.follow(asked.and_then(|asked| match asked {
                    Some(asked) => Ok(Self::AsksForTheVersion(asked)),
                    None => installation.load(version, None).map(Self::Loads),
                }));
            }
            Self::AsksForTheVersion(asked) => {
                let is_ended = asked.is_ended();
                if !is_ended && !is_the_last_look {
                    return Ok(());
                }
                let present = if is_ended { asked.version() } else { None };
                let loads = installation.load(version, present.as_deref());
                return self.follow(loads.map(Self::Loads));
            }
            Self::Loads(child) | Self::StartsWhatIsLoaded(child) => match child.try_wait() {
                Ok(Some(status)) => status,
                Ok(None) => return Ok(()),
                Err(cause) => {
                    eprintln!("hanji-app: launchctl was not waited for: {cause}");
                    *self = Self::WasAskedFor;
                    return Ok(());
                }
            },
            Self::WasAskedFor => return Ok(()),
        };
        if is_switched_off(ended) {
            return Err(Reason::HolderSwitchedOff);
        }
        let was_loaded_before = matches!(self, Self::Loads(_)) && !ended.success();
        if was_loaded_before {
            let started = installation.start_what_is_loaded();
            return self.follow(started.map(Self::StartsWhatIsLoaded));
        }
        *self = Self::WasAskedFor;
        Ok(())
    }

    fn follow(&mut self, next: Result<Self, Failure>) -> Result<(), Reason> {
        match next {
            Ok(next) => {
                *self = next;
                Ok(())
            }
            Err(failure) => {
                eprintln!("hanji-app: {failure}");
                *self = Self::WasAskedFor;
                reason_of(&failure).map_or(Ok(()), Err)
            }
        }
    }
}
