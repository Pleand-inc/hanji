use std::io;

use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};

use crate::{Failure, OpenFiles};

impl OpenFiles {
    #[must_use]
    pub fn of_this_process() -> Self {
        let limit = getrlimit(Resource::Nofile);
        Self {
            soft: limit.current,
            hard: limit.maximum,
        }
    }

    pub fn set(self) -> Result<(), Failure> {
        if self == Self::of_this_process() {
            return Ok(());
        }
        let limit = Rlimit {
            current: self.soft,
            maximum: self.hard,
        };
        setrlimit(Resource::Nofile, limit).map_err(|cause| io::Error::from(cause).into())
    }
}
