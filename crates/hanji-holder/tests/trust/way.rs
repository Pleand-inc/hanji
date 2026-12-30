#![cfg(test)]

use std::io::{self, ErrorKind, Read, Write};
use std::path::Path;
use std::time::Duration;

use hanji_system::{Endpoint, Interests, Received, Waiting};

pub struct Way {
    endpoint: Endpoint,
    longest_wait: Duration,
}

impl Way {
    pub fn is_there(place: &Path) -> bool {
        Endpoint::connect(place).is_ok()
    }

    pub fn to(place: &Path, longest_wait: Duration) -> Self {
        Self {
            endpoint: Endpoint::connect(place).unwrap(),
            longest_wait,
        }
    }

    fn waits_for(&self, asks: impl FnOnce(&mut Interests)) -> io::Result<()> {
        let mut interests = Interests::default();
        asks(&mut interests);
        let ready = Waiting::new()?.until_one_is_ready(&interests, Some(self.longest_wait))?;
        if ready.reads(&self.endpoint) || ready.writes(&self.endpoint) {
            Ok(())
        } else {
            Err(ErrorKind::WouldBlock.into())
        }
    }
}

impl Read for Way {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        loop {
            match self.endpoint.receive(bytes)? {
                Received::Bytes(count) => return Ok(count),
                Received::TheEnd => return Ok(0),
                Received::NothingYet => {
                    self.waits_for(|interests| interests.wait_to_read(&self.endpoint))?;
                }
            }
        }
    }
}

impl Write for Way {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        loop {
            match self.endpoint.send(bytes)? {
                0 => self.waits_for(|interests| interests.wait_to_write(&self.endpoint))?,
                count => return Ok(count),
            }
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
