use std::fs::File;
use std::io::{self, PipeReader, PipeWriter, Read};
use std::os::fd::{AsFd, OwnedFd};
use std::process::ChildStdout;

use nix::fcntl::{FcntlArg, OFlag, fcntl};
use rustix::stdio::{dup2_stdin, dup2_stdout};

use super::bytes::{received_from, sent_to};
use super::waiting::Source;
use crate::{Awaited, Failure, Received};

const NOTHING: &str = "/dev/null";
const BYTES_READ_AT_ONCE: usize = 64;

#[derive(Debug)]
pub struct ReadingEnd {
    file: File,
}

#[derive(Debug)]
pub struct WritingEnd {
    file: File,
}

#[derive(Debug)]
pub struct StandardInput {
    pub(super) file: File,
}

fn that_never_waits(end: OwnedFd) -> Result<File, Failure> {
    fcntl(&end, FcntlArg::F_SETFL(OFlag::O_NONBLOCK)).map_err(io::Error::from)?;
    Ok(end.into())
}

pub fn take_the_standard_ends() -> Result<(ReadingEnd, WritingEnd), Failure> {
    let input = io::stdin().as_fd().try_clone_to_owned();
    let output = io::stdout().as_fd().try_clone_to_owned();
    dup2_stdin(File::open(NOTHING)?).map_err(io::Error::from)?;
    dup2_stdout(io::stderr()).map_err(io::Error::from)?;
    Ok((
        ReadingEnd {
            file: that_never_waits(input?)?,
        },
        WritingEnd {
            file: that_never_waits(output?)?,
        },
    ))
}

impl ReadingEnd {
    pub fn over(pipe: PipeReader) -> Result<Self, Failure> {
        that_never_waits(pipe.into()).map(|file| Self { file })
    }

    pub fn of_a_program(says: ChildStdout) -> Result<Self, Failure> {
        that_never_waits(says.into()).map(|file| Self { file })
    }

    pub fn receive(&mut self, buffer: &mut [u8]) -> Result<Received, Failure> {
        received_from(&mut self.file, buffer)
    }
}

impl WritingEnd {
    pub fn over(pipe: PipeWriter) -> Result<Self, Failure> {
        that_never_waits(pipe.into()).map(|file| Self { file })
    }

    pub fn send(&mut self, bytes: &[u8]) -> Result<usize, Failure> {
        sent_to(&mut self.file, bytes)
    }
}

impl StandardInput {
    pub fn of_this_program() -> Result<Self, Failure> {
        let input = io::stdin().as_fd().try_clone_to_owned()?;
        Ok(Self { file: input.into() })
    }

    pub fn has_ended_once_it_is_ready(&mut self) -> bool {
        let mut bytes = [0; BYTES_READ_AT_ONCE];
        self.file.read(&mut bytes).is_ok_and(|count| count == 0)
    }
}

impl Awaited for ReadingEnd {
    fn source(&self) -> Source {
        Source::of(&self.file)
    }
}

impl Awaited for WritingEnd {
    fn source(&self) -> Source {
        Source::of(&self.file)
    }
}
