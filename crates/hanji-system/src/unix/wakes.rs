use std::io::{ErrorKind, Write};
use std::os::unix::net::UnixStream;

use signal_hook::consts::{SIGCHLD, SIGTERM};
use signal_hook::low_level::pipe;

use super::bytes::received_from;
use super::waiting::Source;
use crate::{Awaited, Failure, Received};

const BYTES_READ_AT_ONCE: usize = 64;

#[derive(Debug)]
pub struct Wakes {
    stream: UnixStream,
}

#[derive(Debug)]
pub struct Waker {
    stream: UnixStream,
}

impl Wakes {
    pub fn pair() -> Result<(Self, Waker), Failure> {
        let (woken, wakes) = UnixStream::pair()?;
        woken.set_nonblocking(true)?;
        wakes.set_nonblocking(true)?;
        Ok((Self { stream: woken }, Waker { stream: wakes }))
    }

    pub fn when_this_program_is_told_to_end() -> Result<Self, Failure> {
        let (woken, by_the_signal) = Self::pair()?;
        pipe::register(SIGTERM, by_the_signal.stream)?;
        Ok(woken)
    }

    pub fn when_a_child_changes() -> Result<(Self, Waker), Failure> {
        let (woken, by_the_signal) = Self::pair()?;
        let waker = by_the_signal.another()?;
        pipe::register(SIGCHLD, by_the_signal.stream)?;
        Ok((woken, waker))
    }

    pub fn drain(&mut self) -> Result<(), Failure> {
        self.took_a_wake().map(drop)
    }

    pub fn took_a_wake(&mut self) -> Result<bool, Failure> {
        let mut bytes = [0; BYTES_READ_AT_ONCE];
        let mut was_woken = false;
        loop {
            match received_from(&mut self.stream, &mut bytes)? {
                Received::Bytes(_) => was_woken = true,
                Received::NothingYet | Received::TheEnd => return Ok(was_woken),
            }
        }
    }
}

impl Waker {
    pub fn wake(&mut self) -> Result<(), Failure> {
        match self.stream.write_all(&[0]) {
            Err(cause) if cause.kind() != ErrorKind::WouldBlock => Err(cause.into()),
            Ok(()) | Err(_) => Ok(()),
        }
    }

    pub fn another(&self) -> Result<Self, Failure> {
        let stream = self.stream.try_clone()?;
        Ok(Self { stream })
    }
}

impl Awaited for Wakes {
    fn source(&self) -> Source {
        Source::of(&self.stream)
    }
}
