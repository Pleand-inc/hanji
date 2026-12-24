use std::io;

use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
use serde::{Deserialize, Serialize};

pub const MOST_OPEN_FILES: u64 = 1_024;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct OpenFiles {
    pub soft: Option<u64>,
    pub hard: Option<u64>,
}

impl OpenFiles {
    #[must_use]
    pub fn of_this_process() -> Self {
        let limit = getrlimit(Resource::Nofile);
        Self {
            soft: limit.current,
            hard: limit.maximum,
        }
    }

    #[must_use]
    pub fn raised_to(self, wanted: u64) -> Self {
        let reachable = self.hard.map_or(wanted, |hard| hard.min(wanted));
        Self {
            soft: self.soft.map(|soft| soft.max(reachable)),
            hard: self.hard,
        }
    }

    pub fn set(self) -> io::Result<()> {
        if self == Self::of_this_process() {
            return Ok(());
        }
        let limit = Rlimit {
            current: self.soft,
            maximum: self.hard,
        };
        setrlimit(Resource::Nofile, limit).map_err(io::Error::from)
    }
}
