use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::PathBuf;

use super::endpoint::Endpoint;
use super::ends::StandardInput;
use super::listener::Listener;
use super::lock::Lock;
use super::pseudo_terminal::PseudoTerminal;
use super::user::User;
use super::waiting::Source;
use crate::{Awaited, Failure};

impl<End: AsFd> Awaited for End {
    fn source(&self) -> Source {
        Source::of(self)
    }
}

impl AsFd for Listener {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.socket.as_fd()
    }
}

impl AsFd for Lock {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.file.as_fd()
    }
}

impl AsFd for StandardInput {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.file.as_fd()
    }
}

impl TryFrom<OwnedFd> for Endpoint {
    type Error = Failure;

    fn try_from(endpoint: OwnedFd) -> Result<Self, Failure> {
        Self::over(endpoint.into())
    }
}

impl From<OwnedFd> for Lock {
    fn from(lock: OwnedFd) -> Self {
        Self { file: lock.into() }
    }
}

impl From<OwnedFd> for StandardInput {
    fn from(input: OwnedFd) -> Self {
        Self { file: input.into() }
    }
}

impl Listener {
    #[must_use]
    pub fn handed_on(socket: OwnedFd, place: PathBuf, user: User) -> Self {
        Self {
            socket: socket.into(),
            place,
            user,
        }
    }
}

impl PseudoTerminal {
    #[must_use]
    pub fn of_both_ends(primary: OwnedFd, replica: OwnedFd) -> Self {
        Self { primary, replica }
    }

    #[must_use]
    pub fn both_ends(&self) -> [BorrowedFd<'_>; 2] {
        [self.primary.as_fd(), self.replica.as_fd()]
    }
}
