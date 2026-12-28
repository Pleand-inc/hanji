use std::io::{self, ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::closed_ends::unless_the_other_end_has_closed;

pub struct LineUntil {
    stream: UnixStream,
    last: Instant,
}

impl LineUntil {
    pub fn to(place: &Path, last: Instant) -> io::Result<Self> {
        let stream = UnixStream::connect(place)?;
        Ok(Self { stream, last })
    }

    fn time_left(&self) -> io::Result<Duration> {
        self.last
            .checked_duration_since(Instant::now())
            .filter(|left| !left.is_zero())
            .ok_or_else(|| ErrorKind::TimedOut.into())
    }
}

impl Read for LineUntil {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let left = self.time_left()?;
        unless_the_other_end_has_closed(self.stream.set_read_timeout(Some(left)))?;
        self.stream.read(buffer)
    }
}

impl Write for LineUntil {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let left = self.time_left()?;
        unless_the_other_end_has_closed(self.stream.set_write_timeout(Some(left)))?;
        self.stream.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}
