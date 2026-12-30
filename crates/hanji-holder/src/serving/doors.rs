use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use hanji_system::{Awaited, Caller, Endpoint, Listener, Lock, Source, User};

use super::failure::Failure;

const WAY_FOR_VIEWERS: &str = if cfg!(windows) {
    "holder.pipe"
} else {
    "holder.sock"
};
const WAY_FOR_ACTS: &str = if cfg!(windows) {
    "trust.pipe"
} else {
    "trust.sock"
};
const LOCK: &str = "holder.lock";
const MOST_TAKEN_A_ROUND: usize = 64;
const REST_WITHOUT_A_DESCRIPTOR: Duration = Duration::from_millis(100);

#[must_use]
pub fn socket_for_viewers_in(folder: &Path) -> PathBuf {
    folder.join(WAY_FOR_VIEWERS)
}

#[must_use]
pub fn socket_for_acts_in(folder: &Path) -> PathBuf {
    folder.join(WAY_FOR_ACTS)
}

fn no_socket(failure: hanji_system::Failure) -> Failure {
    match failure {
        hanji_system::Failure::PathTooLong(length) => Failure::SocketPathTooLong(length),
        hanji_system::Failure::HeldByAnother
        | hanji_system::Failure::NoMoreOfTheSystem(_)
        | hanji_system::Failure::Refused(_) => Failure::NoSocket(failure.into()),
    }
}

fn no_lock(failure: hanji_system::Failure) -> Failure {
    match failure {
        hanji_system::Failure::HeldByAnother => Failure::AnotherHolderRuns,
        hanji_system::Failure::PathTooLong(_)
        | hanji_system::Failure::NoMoreOfTheSystem(_)
        | hanji_system::Failure::Refused(_) => Failure::NoLock(failure.into()),
    }
}

pub fn no_path_is_too_long_in(folder: &Path) -> Result<(), Failure> {
    [socket_for_viewers_in(folder), socket_for_acts_in(folder)]
        .iter()
        .try_for_each(|path| Listener::takes_the_place(path))
        .map_err(no_socket)
}

pub fn lock_in(folder: &Path) -> Result<Lock, Failure> {
    Lock::take(&folder.join(LOCK)).map_err(no_lock)
}

#[derive(Debug, Default)]
pub struct Entered {
    pub endpoints: Vec<Endpoint>,
    pub refused: Option<hanji_system::Failure>,
}

#[derive(Debug)]
pub struct Door {
    pub listener: Listener,
    rests_until: Option<Instant>,
}

impl Door {
    pub fn open(path: PathBuf, user: User) -> Result<Self, Failure> {
        Listener::open(path, user).map(Self::of).map_err(no_socket)
    }

    pub fn of(listener: Listener) -> Self {
        Self {
            listener,
            rests_until: None,
        }
    }

    pub fn rests_until(&self) -> Option<Instant> {
        self.rests_until
    }

    pub fn let_in(&mut self, now: Instant) -> Entered {
        self.rests_until.take_if(|until| now >= *until);
        let mut entered = Entered::default();
        if self.rests_until.is_some() {
            return entered;
        }
        for _ in 0..MOST_TAKEN_A_ROUND {
            match self.listener.next_caller() {
                Ok(Caller::LetIn(endpoint)) => entered.endpoints.push(endpoint),
                Ok(Caller::TurnedAway) => {}
                Ok(Caller::Nobody) => break,
                Err(cause) => {
                    self.rests_until = Some(now + REST_WITHOUT_A_DESCRIPTOR);
                    entered.refused = Some(cause);
                    break;
                }
            }
        }
        entered
    }

    pub fn close(&self) {
        self.listener.close();
    }
}

impl Awaited for Door {
    fn source(&self) -> Source {
        self.listener.source()
    }
}
