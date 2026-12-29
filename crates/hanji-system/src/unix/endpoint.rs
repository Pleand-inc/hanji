use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Instant;

use super::bytes::{received_from, sent_to};
use super::waiting::Source;
use crate::{Awaited, Failure, Received};

#[derive(Debug)]
pub struct Endpoint {
    stream: UnixStream,
}

impl Endpoint {
    pub fn pair() -> Result<(Self, Self), Failure> {
        let (one, other) = UnixStream::pair()?;
        Ok((Self::over(one)?, Self::over(other)?))
    }

    pub fn connect(place: &Path) -> Result<Self, Failure> {
        Self::over(UnixStream::connect(place)?)
    }

    pub(super) fn over(stream: UnixStream) -> Result<Self, Failure> {
        stream.set_nonblocking(true)?;
        Ok(Self { stream })
    }

    pub fn receive(&mut self, buffer: &mut [u8]) -> Result<Received, Failure> {
        received_from(&mut self.stream, buffer)
    }

    pub fn send(&mut self, bytes: &[u8]) -> Result<usize, Failure> {
        sent_to(&mut self.stream, bytes)
    }

    pub fn close_once_it_has_sent(self, _by: Instant) {}
}

impl Awaited for Endpoint {
    fn source(&self) -> Source {
        Source::of(&self.stream)
    }
}
