use std::fmt;
use std::io::ErrorKind;

use hanji_configuration::pipe::fault::Fault;
use hanji_configuration::pipe::frame::Incoming;
use hanji_configuration::pipe::told::Told;
use hanji_system::{Interests, ReadingEnd, Received, WritingEnd, take_the_standard_ends};

const BYTES_READ_AT_ONCE: usize = 8_192;

#[derive(Debug)]
pub enum Failure {
    NoEnds(hanji_system::Failure),
    Unread(hanji_system::Failure),
    Untold(hanji_system::Failure),
    Misunderstood(Fault),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoEnds(cause) => {
                write!(
                    formatter,
                    "the standard input or output was not taken: {cause}"
                )
            }
            Self::Unread(cause) => write!(formatter, "the window was not read: {cause}"),
            Self::Untold(cause) => write!(formatter, "the window was not told: {cause}"),
            Self::Misunderstood(cause) => {
                write!(
                    formatter,
                    "a message of the window was not understood: {cause}"
                )
            }
        }
    }
}

#[derive(Debug)]
pub struct Ends {
    reading: ReadingEnd,
    writing: WritingEnd,
    incoming: Incoming,
    outgoing: Vec<u8>,
    is_ended: bool,
}

fn tells_that_nobody_reads(failure: &hanji_system::Failure) -> bool {
    failure
        .of_the_system()
        .is_some_and(|cause| cause.kind() == ErrorKind::BrokenPipe)
}

impl Ends {
    pub fn of_this_program() -> Result<Self, Failure> {
        take_the_standard_ends()
            .map(|(reading, writing)| Self::over(reading, writing))
            .map_err(Failure::NoEnds)
    }

    #[must_use]
    pub fn over(reading: ReadingEnd, writing: WritingEnd) -> Self {
        Self {
            reading,
            writing,
            incoming: Incoming::default(),
            outgoing: Vec::new(),
            is_ended: false,
        }
    }

    #[must_use]
    pub fn is_ended(&self) -> bool {
        self.is_ended
    }

    #[must_use]
    pub fn bytes_that_wait(&self) -> usize {
        self.outgoing.len()
    }

    pub fn tell(&mut self, message: &[u8]) {
        self.outgoing.extend(message);
    }

    pub fn interests(&self) -> Interests {
        let mut interests = Interests::default();
        interests.wait_to_read(&self.reading);
        if !self.outgoing.is_empty() {
            interests.wait_to_write(&self.writing);
        }
        interests
    }

    pub fn move_what_can_move(&mut self) -> Result<(), Failure> {
        self.write_what_fits()?;
        self.read_what_came()
    }

    pub fn told(&mut self) -> Result<Option<Told>, Failure> {
        let message = self.incoming.message().map_err(Failure::Misunderstood)?;
        message
            .map(|message| Told::read(&message))
            .transpose()
            .map_err(Failure::Misunderstood)
    }

    fn write_what_fits(&mut self) -> Result<(), Failure> {
        let mut written = 0;
        while let Some(rest) = self.outgoing.get(written..)
            && !rest.is_empty()
        {
            match self.writing.send(rest) {
                Ok(0) => break,
                Ok(count) => written += count,
                Err(cause) if tells_that_nobody_reads(&cause) => {
                    self.is_ended = true;
                    break;
                }
                Err(cause) => return Err(Failure::Untold(cause)),
            }
        }
        drop(self.outgoing.drain(..written));
        Ok(())
    }

    fn read_what_came(&mut self) -> Result<(), Failure> {
        let mut buffer = [0; BYTES_READ_AT_ONCE];
        loop {
            match self.reading.receive(&mut buffer).map_err(Failure::Unread)? {
                Received::Bytes(count) => {
                    self.incoming.add(buffer.get(..count).unwrap_or_default());
                }
                Received::NothingYet => return Ok(()),
                Received::TheEnd => {
                    self.is_ended = true;
                    return Ok(());
                }
            }
        }
    }
}
