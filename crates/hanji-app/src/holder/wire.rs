use std::path::Path;
use std::time::Instant;

use hanji_protocol::fault::Fault;
use hanji_protocol::frame::{BYTES_OF_THE_LENGTH, message_at_the_start};
use hanji_system::{Endpoint, Failure, Interests, Received};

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
        self.count() == 0
    }

    #[must_use]
    pub fn count(&self) -> usize {
        self.bytes.len().saturating_sub(self.taken)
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
    endpoint: Endpoint,
    pub incoming: Incoming,
    outgoing: Vec<u8>,
    is_ended: bool,
}

impl Wire {
    pub fn to_the_socket(socket: &Path) -> Result<Self, Failure> {
        Endpoint::connect(socket).map(Self::over)
    }

    #[must_use]
    pub fn over(endpoint: Endpoint) -> Self {
        Self {
            endpoint,
            incoming: Incoming::default(),
            outgoing: Vec::new(),
            is_ended: false,
        }
    }

    pub fn put(&mut self, bytes: &[u8]) {
        self.outgoing.extend(bytes);
    }

    #[must_use]
    pub fn is_ended(&self) -> bool {
        self.is_ended
    }

    pub fn interests(&self) -> Interests {
        let mut interests = Interests::default();
        if !self.is_ended {
            interests.wait_to_read(&self.endpoint);
            if !self.outgoing.is_empty() {
                interests.wait_to_write(&self.endpoint);
            }
        }
        interests
    }

    pub fn move_what_can_move(&mut self) {
        self.move_until_more_came_than(usize::MAX);
    }

    pub fn move_until_more_came_than(&mut self, most: usize) {
        self.write_what_fits();
        self.read_until_more_came_than(most);
    }

    pub fn close_once_it_has_sent(self, by: Instant) {
        self.endpoint.close_once_it_has_sent(by);
    }

    fn write_what_fits(&mut self) {
        let mut written = 0;
        while let Some(rest) = self.outgoing.get(written..)
            && !rest.is_empty()
        {
            match self.endpoint.send(rest) {
                Ok(0) => break,
                Ok(count) => written += count,
                Err(_) => {
                    self.outgoing.clear();
                    return;
                }
            }
        }
        drop(self.outgoing.drain(..written));
    }

    fn read_until_more_came_than(&mut self, most: usize) {
        let mut buffer = vec![0; BYTES_READ_AT_ONCE];
        while !self.is_ended && self.incoming.count() <= most {
            match self.endpoint.receive(&mut buffer) {
                Ok(Received::Bytes(count)) => {
                    self.incoming.came(buffer.get(..count).unwrap_or_default());
                }
                Ok(Received::NothingYet) => return,
                Ok(Received::TheEnd) | Err(_) => self.is_ended = true,
            }
        }
    }
}
