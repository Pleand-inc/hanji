use std::fmt;
use std::io;
use std::path::Path;

use hanji_protocol::fault::{Fault, NotWritten};
use hanji_protocol::first::FirstMessage;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::versions::SPOKEN;
use nix::errno::Errno;

use crate::holder::wire::Wire;
use crate::pipe::waiting::Interest;

#[derive(Debug)]
pub enum Failure {
    NotReached(io::Error),
    NotWritten(NotWritten),
    Misunderstood(Fault),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotReached(cause) => write!(formatter, "the holder was not reached: {cause}"),
            Self::NotWritten(cause) => write!(formatter, "a message was not written: {cause}"),
            Self::Misunderstood(cause) => {
                write!(
                    formatter,
                    "a message of the holder was not understood: {cause}"
                )
            }
        }
    }
}

pub fn first_message((purpose, version): (Purpose, &str)) -> Result<Vec<u8>, NotWritten> {
    FirstMessage {
        versions: SPOKEN,
        purpose,
        version_of_the_program: version.to_owned(),
    }
    .to_bytes()
}

#[derive(Debug)]
pub struct Line {
    wire: Wire,
}

impl Line {
    pub fn to_the_socket(
        socket: &Path,
        (purpose, version): (Purpose, &str),
    ) -> Result<Self, Failure> {
        let mut wire = Wire::to_the_socket(socket).map_err(Failure::NotReached)?;
        wire.put(&first_message((purpose, version)).map_err(Failure::NotWritten)?);
        Ok(Self { wire })
    }

    pub fn put(&mut self, bytes: &[u8]) {
        self.wire.put(bytes);
    }

    #[must_use]
    pub fn is_ended(&self) -> bool {
        self.wire.is_ended()
    }

    pub fn interests(&self) -> Result<Vec<Interest>, Errno> {
        self.wire.interests()
    }

    pub fn move_what_can_move(&mut self) {
        self.wire.move_what_can_move();
    }

    pub fn told(&mut self) -> Result<Option<FromHolder>, Failure> {
        self.wire
            .incoming
            .next(FromHolder::read)
            .map_err(Failure::Misunderstood)
    }
}
