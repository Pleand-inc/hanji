use std::io::{self, ErrorKind, Read, Write};
use std::net::Shutdown;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::Errno;

use super::failure::Failure;
use crate::closed_ends::unless_nobody_is_connected;

struct Line {
    stream: UnixStream,
    last: Option<Instant>,
}

impl Line {
    fn left(&self) -> io::Result<Option<Duration>> {
        let left = self
            .last
            .map(|last| last.saturating_duration_since(Instant::now()));
        if left.is_some_and(|left| left.is_zero()) {
            Err(ErrorKind::TimedOut.into())
        } else {
            Ok(left)
        }
    }

    fn wait_for(&self, events: PollFlags) -> io::Result<()> {
        loop {
            let left = self
                .left()?
                .map(Timespec::try_from)
                .transpose()
                .map_err(io::Error::other)?;
            let mut asked = [PollFd::new(&self.stream, events)];
            match poll(&mut asked, left.as_ref()) {
                Ok(0) => return Err(ErrorKind::TimedOut.into()),
                Ok(_) => return Ok(()),
                Err(Errno::INTR) => {}
                Err(cause) => return Err(cause.into()),
            }
        }
    }

    fn give(&mut self, request: &[u8]) -> io::Result<()> {
        let mut rest = request;
        while !rest.is_empty() {
            self.wait_for(PollFlags::OUT)?;
            match self.stream.write(rest) {
                Ok(0) => return Err(ErrorKind::WriteZero.into()),
                Ok(written) => rest = rest.get(written..).unwrap_or_default(),
                Err(cause) if is_to_try_again(&cause) => {}
                Err(cause) => return Err(cause),
            }
        }
        unless_nobody_is_connected(self.stream.shutdown(Shutdown::Write))
    }

    fn take_all(&mut self) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.read_to_end(&mut bytes)?;
        Ok(bytes)
    }
}

fn is_to_try_again(cause: &io::Error) -> bool {
    [ErrorKind::WouldBlock, ErrorKind::Interrupted].contains(&cause.kind())
}

impl Read for Line {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        loop {
            self.wait_for(PollFlags::IN)?;
            match self.stream.read(bytes) {
                Err(cause) if cause.kind() == ErrorKind::WouldBlock => {}
                taken => return taken,
            }
        }
    }
}

struct Started {
    child: Child,
    talk: Line,
    words: Line,
}

struct Output {
    answer: Vec<u8>,
    words: Vec<u8>,
}

impl Started {
    fn of(program: &Path, last: Option<Instant>) -> io::Result<Self> {
        let (talk, talk_of_the_program) = UnixStream::pair()?;
        let (words, words_of_the_program) = UnixStream::pair()?;
        talk.set_nonblocking(true)?;
        words.set_nonblocking(true)?;
        let child = Command::new(program)
            .stdin(Stdio::from(OwnedFd::from(talk_of_the_program.try_clone()?)))
            .stdout(Stdio::from(OwnedFd::from(talk_of_the_program)))
            .stderr(Stdio::from(OwnedFd::from(words_of_the_program)))
            .spawn()?;
        Ok(Self {
            child,
            talk: Line { stream: talk, last },
            words: Line {
                stream: words,
                last,
            },
        })
    }

    fn output(&mut self) -> io::Result<Output> {
        let words = self.words.take_all()?;
        let answer = self.talk.take_all()?;
        Ok(Output { answer, words })
    }

    fn give_up(&mut self, cause: io::Error) -> Failure {
        if let Err(cause) = self.child.kill().and_then(|()| self.child.wait()) {
            return Failure::CutShort(cause);
        }
        if [ErrorKind::WouldBlock, ErrorKind::TimedOut].contains(&cause.kind()) {
            Failure::NotInTime
        } else {
            Failure::CutShort(cause)
        }
    }
}

pub(super) fn output_of(
    program: &Path,
    request: &[u8],
    longest_wait: Option<Duration>,
) -> Result<Vec<u8>, Failure> {
    let last = longest_wait.map(|wait| Instant::now() + wait);
    let mut started = Started::of(program, last).map_err(Failure::NotStarted)?;
    let given = started.talk.give(request);
    let output = started.output().map_err(|cause| started.give_up(cause))?;
    let status = started.child.wait().map_err(Failure::CutShort)?;
    if status.success() {
        given.map_err(Failure::CutShort)?;
        Ok(output.answer)
    } else {
        let words = String::from_utf8_lossy(&output.words).trim_end().to_owned();
        Err(Failure::told_by(status, words))
    }
}
