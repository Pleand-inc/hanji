use std::fmt;
use std::fs::File;
use std::io::{self, ErrorKind, Read, Write};
use std::os::fd::{AsFd, OwnedFd};

use hanji_configuration::pipe::fault::Fault;
use hanji_configuration::pipe::frame::Incoming;
use hanji_configuration::pipe::told::Told;
use nix::errno::Errno;
use nix::fcntl::{FcntlArg, OFlag, fcntl};
use nix::unistd::{dup2_stdin, dup2_stdout};

use crate::pipe::waiting::Interest;

const BYTES_READ_AT_ONCE: usize = 8_192;
const NOTHING: &str = "/dev/null";

#[derive(Debug)]
pub enum Failure {
    NoEnds(io::Error),
    Unprepared(Errno),
    Unread(io::Error),
    Untold(io::Error),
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
            Self::Unprepared(cause) => write!(formatter, "a pipe was not prepared: {cause}"),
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
    reading: File,
    writing: File,
    incoming: Incoming,
    outgoing: Vec<u8>,
    is_ended: bool,
}

impl Ends {
    pub fn of_this_program() -> Result<Self, Failure> {
        let input = io::stdin().as_fd().try_clone_to_owned();
        let output = io::stdout().as_fd().try_clone_to_owned();
        let nothing = File::open(NOTHING).map_err(Failure::NoEnds)?;
        dup2_stdin(&nothing).map_err(Failure::Unprepared)?;
        dup2_stdout(io::stderr()).map_err(Failure::Unprepared)?;
        Self::over(
            input.map_err(Failure::NoEnds)?,
            output.map_err(Failure::NoEnds)?,
        )
    }

    pub fn over(reading: OwnedFd, writing: OwnedFd) -> Result<Self, Failure> {
        for end in [&reading, &writing] {
            fcntl(end, FcntlArg::F_SETFL(OFlag::O_NONBLOCK)).map_err(Failure::Unprepared)?;
        }
        Ok(Self {
            reading: File::from(reading),
            writing: File::from(writing),
            incoming: Incoming::default(),
            outgoing: Vec::new(),
            is_ended: false,
        })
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

    pub fn interests(&self) -> Result<Vec<Interest>, Failure> {
        let mut interests = vec![Interest::to_read(&self.reading).map_err(Failure::Unprepared)?];
        if !self.outgoing.is_empty() {
            interests.push(Interest::to_write(&self.writing).map_err(Failure::Unprepared)?);
        }
        Ok(interests)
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
            match self.writing.write(rest) {
                Ok(0) => break,
                Ok(count) => written += count,
                Err(cause) if cause.kind() == ErrorKind::Interrupted => {}
                Err(cause) if cause.kind() == ErrorKind::WouldBlock => break,
                Err(cause) if cause.kind() == ErrorKind::BrokenPipe => {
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
            match self.reading.read(&mut buffer) {
                Ok(0) => {
                    self.is_ended = true;
                    return Ok(());
                }
                Ok(count) => self.incoming.add(buffer.get(..count).unwrap_or_default()),
                Err(cause) if cause.kind() == ErrorKind::Interrupted => {}
                Err(cause) if cause.kind() == ErrorKind::WouldBlock => return Ok(()),
                Err(cause) => return Err(Failure::Unread(cause)),
            }
        }
    }
}
