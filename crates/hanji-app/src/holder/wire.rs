use std::io::{self, ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;

use hanji_protocol::fault::Fault;
use hanji_protocol::frame::{BYTES_OF_THE_LENGTH, message_at_the_start};
use nix::errno::Errno;

use crate::pipe::waiting::Interest;

const BYTES_READ_AT_ONCE: usize = 65_536;

#[derive(Debug, Default)]
pub struct Incoming {
    bytes: Vec<u8>,
    taken: usize,
}

impl Incoming {
    pub fn came(&mut self, bytes: &[u8]) {
        self.bytes.extend(bytes);
    }

    #[must_use]
    pub fn is_between_two_messages(&self) -> bool {
        self.taken == self.bytes.len()
    }

    pub fn next<T>(
        &mut self,
        read: impl FnOnce(&[u8]) -> Result<T, Fault>,
    ) -> Result<Option<T>, Fault> {
        let left = self.bytes.get(self.taken..).unwrap_or_default();
        let Some((message, _)) = message_at_the_start(left)? else {
            drop(self.bytes.drain(..self.taken));
            self.taken = 0;
            return Ok(None);
        };
        let told = read(message)?;
        self.taken += BYTES_OF_THE_LENGTH + message.len();
        Ok(Some(told))
    }
}

#[derive(Debug)]
pub struct Wire {
    stream: UnixStream,
    pub incoming: Incoming,
    outgoing: Vec<u8>,
    is_ended: bool,
}

impl Wire {
    pub fn to_the_socket(socket: &Path) -> io::Result<Self> {
        let stream = UnixStream::connect(socket)?;
        stream.set_nonblocking(true)?;
        Ok(Self {
            stream,
            incoming: Incoming::default(),
            outgoing: Vec::new(),
            is_ended: false,
        })
    }

    pub fn put(&mut self, bytes: &[u8]) {
        self.outgoing.extend(bytes);
    }

    #[must_use]
    pub fn is_ended(&self) -> bool {
        self.is_ended
    }

    pub fn interests(&self) -> Result<Vec<Interest>, Errno> {
        let mut interests = Vec::new();
        if !self.is_ended {
            interests.push(Interest::to_read(&self.stream)?);
            if !self.outgoing.is_empty() {
                interests.push(Interest::to_write(&self.stream)?);
            }
        }
        Ok(interests)
    }

    pub fn move_what_can_move(&mut self) {
        self.write_what_fits();
        self.read_what_came();
    }

    fn write_what_fits(&mut self) {
        let mut written = 0;
        while let Some(rest) = self.outgoing.get(written..)
            && !rest.is_empty()
        {
            match self.stream.write(rest) {
                Ok(0) => break,
                Ok(count) => written += count,
                Err(cause) if cause.kind() == ErrorKind::Interrupted => {}
                Err(cause) if cause.kind() == ErrorKind::WouldBlock => break,
                Err(_) => {
                    self.outgoing.clear();
                    return;
                }
            }
        }
        drop(self.outgoing.drain(..written));
    }

    fn read_what_came(&mut self) {
        let mut buffer = vec![0; BYTES_READ_AT_ONCE];
        while !self.is_ended {
            match self.stream.read(&mut buffer) {
                Ok(0) => self.is_ended = true,
                Ok(count) => self.incoming.came(buffer.get(..count).unwrap_or_default()),
                Err(cause) if cause.kind() == ErrorKind::Interrupted => {}
                Err(cause) if cause.kind() == ErrorKind::WouldBlock => return,
                Err(_) => self.is_ended = true,
            }
        }
    }
}
