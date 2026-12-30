use std::io::{self, ErrorKind};

use crossbeam_channel::{Receiver, Sender, TrySendError, bounded};

use super::waiting::Source;
use crate::{Awaited, Failure};

#[derive(Debug)]
pub struct Wakes {
    woken: Receiver<()>,
}

#[derive(Debug)]
pub struct Waker {
    wakes: Sender<()>,
}

fn told_by(cause: ctrlc::Error) -> io::Error {
    match cause {
        ctrlc::Error::System(cause) => cause,
        ctrlc::Error::NoSuchSignal(_) | ctrlc::Error::MultipleHandlers => {
            io::Error::other(cause.to_string())
        }
    }
}

impl Wakes {
    pub fn pair() -> Result<(Self, Waker), Failure> {
        let (wakes, woken) = bounded(1);
        Ok((Self { woken }, Waker { wakes }))
    }

    pub fn when_this_program_is_told_to_end() -> Result<Self, Failure> {
        let (woken, mut waker) = Self::pair()?;
        ctrlc::set_handler(move || waker.wake().unwrap_or_else(drop)).map_err(told_by)?;
        Ok(woken)
    }

    pub fn when_a_child_changes() -> Result<(Self, Waker), Failure> {
        Self::pair()
    }

    pub fn drain(&mut self) -> Result<(), Failure> {
        self.took_a_wake().map(drop)
    }

    pub fn took_a_wake(&mut self) -> Result<bool, Failure> {
        Ok(self.woken.try_iter().count() > 0)
    }
}

impl Waker {
    pub fn wake(&mut self) -> Result<(), Failure> {
        match self.wakes.try_send(()) {
            Ok(()) | Err(TrySendError::Full(())) => Ok(()),
            Err(TrySendError::Disconnected(())) => {
                Err(io::Error::from(ErrorKind::BrokenPipe).into())
            }
        }
    }

    pub fn another(&self) -> Result<Self, Failure> {
        Ok(Self {
            wakes: self.wakes.clone(),
        })
    }
}

impl Awaited for Wakes {
    fn source(&self) -> Source {
        Source::of_wakes(&self.woken)
    }
}
