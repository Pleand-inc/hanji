use std::io::{self, ErrorKind, Read, Write};
use std::path::Path;
use std::time::{Duration, Instant};

use hanji_system::{Endpoint, Interests, Ready, Received, Waiting};

pub struct LineUntil {
    endpoint: Endpoint,
    waiting: Waiting,
    last: Instant,
}

impl LineUntil {
    pub fn to(place: &Path, last: Instant) -> io::Result<Self> {
        Ok(Self {
            endpoint: Endpoint::connect(place)?,
            waiting: Waiting::new()?,
            last,
        })
    }

    fn time_left(&self) -> io::Result<Duration> {
        self.last
            .checked_duration_since(Instant::now())
            .filter(|left| !left.is_zero())
            .ok_or_else(|| ErrorKind::TimedOut.into())
    }

    fn what_is_ready_of(&self, interests: &Interests) -> io::Result<Ready> {
        let left = self.time_left()?;
        Ok(self.waiting.until_one_is_ready(interests, Some(left))?)
    }
}

impl Read for LineUntil {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        loop {
            let mut interests = Interests::default();
            interests.wait_to_read(&self.endpoint);
            if !self.what_is_ready_of(&interests)?.reads(&self.endpoint) {
                continue;
            }
            match self.endpoint.receive(buffer)? {
                Received::Bytes(count) => return Ok(count),
                Received::NothingYet => {}
                Received::TheEnd => return Ok(0),
            }
        }
    }
}

impl Write for LineUntil {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut sent = 0;
        while sent == 0 && !bytes.is_empty() {
            let mut interests = Interests::default();
            interests.wait_to_write(&self.endpoint);
            if self.what_is_ready_of(&interests)?.writes(&self.endpoint) {
                sent = self.endpoint.send(bytes)?;
            }
        }
        Ok(sent)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
