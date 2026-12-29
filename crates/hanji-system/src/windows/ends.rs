use std::fs::File;
use std::io::{self, PipeReader, PipeWriter, Read, Write};
use std::os::windows::io::AsHandle;
use std::process::ChildStdout;
use std::thread;

use super::queues::{Arriving, Leaving, queue, read_to_the_end, write_what_comes};
use super::waiting::Source;
use crate::{Awaited, Failure, Received};

const BYTES_READ_AT_ONCE: usize = 64;

#[derive(Debug)]
pub struct ReadingEnd {
    arriving: Arriving,
}

#[derive(Debug)]
pub struct WritingEnd {
    leaving: Leaving,
}

#[derive(Debug)]
pub struct StandardInput {
    input: ReadingEnd,
}

fn standard_input() -> io::Result<File> {
    let input = io::stdin().as_handle().try_clone_to_owned()?;
    Ok(input.into())
}

pub fn take_the_standard_ends() -> Result<(ReadingEnd, WritingEnd), Failure> {
    let output = io::stdout().as_handle().try_clone_to_owned()?;
    Ok((
        ReadingEnd::of(standard_input()?)?,
        WritingEnd::of(File::from(output))?,
    ))
}

impl ReadingEnd {
    fn of(from: impl Read + Send + 'static) -> Result<Self, Failure> {
        let (came, pieces) = queue();
        thread::Builder::new()
            .name("reading-end".to_owned())
            .spawn(move || read_to_the_end(from, |piece| came.send(piece).is_ok()))?;
        Ok(Self {
            arriving: Arriving::from(pieces),
        })
    }

    pub fn over(pipe: PipeReader) -> Result<Self, Failure> {
        Self::of(pipe)
    }

    pub fn of_a_program(says: ChildStdout) -> Result<Self, Failure> {
        Self::of(says)
    }

    pub fn receive(&mut self, buffer: &mut [u8]) -> Result<Received, Failure> {
        Ok(self.arriving.receive(buffer))
    }
}

impl WritingEnd {
    fn of(to: impl Write + Send + 'static) -> Result<Self, Failure> {
        let (room, goes) = queue();
        thread::Builder::new()
            .name("writing-end".to_owned())
            .spawn(move || write_what_comes(&goes, to))?;
        Ok(Self {
            leaving: Leaving { room },
        })
    }

    pub fn over(pipe: PipeWriter) -> Result<Self, Failure> {
        Self::of(pipe)
    }

    pub fn send(&mut self, bytes: &[u8]) -> Result<usize, Failure> {
        self.leaving.send(bytes)
    }
}

impl StandardInput {
    pub fn of_this_program() -> Result<Self, Failure> {
        Ok(Self {
            input: ReadingEnd::of(standard_input()?)?,
        })
    }

    pub fn has_ended_once_it_is_ready(&mut self) -> bool {
        let mut bytes = [0; BYTES_READ_AT_ONCE];
        self.input.arriving.receive(&mut bytes) == Received::TheEnd
    }
}

impl Awaited for ReadingEnd {
    fn source(&self) -> Source {
        Source::of_what_arrives(&self.arriving)
    }
}

impl Awaited for WritingEnd {
    fn source(&self) -> Source {
        Source::of_what_leaves(&self.leaving)
    }
}

impl Awaited for StandardInput {
    fn source(&self) -> Source {
        self.input.source()
    }
}
