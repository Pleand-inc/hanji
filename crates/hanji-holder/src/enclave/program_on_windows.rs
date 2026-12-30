use std::io::{self, ErrorKind, Read, Write};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, sync_channel};
use std::thread;
use std::time::{Duration, Instant};

use super::failure::Failure;

const WITHOUT_A_CONSOLE: u32 = 0x0800_0000;

#[derive(Debug)]
struct Told<T> {
    result: Receiver<io::Result<T>>,
}

impl<T: Send + 'static> Told<T> {
    fn of(act: impl FnOnce() -> io::Result<T> + Send + 'static) -> io::Result<Self> {
        let (tells, result) = sync_channel(1);
        thread::Builder::new()
            .name("enclave-pipe".to_owned())
            .spawn(move || tells.send(act()).unwrap_or_else(drop))?;
        Ok(Self { result })
    }

    fn by(&self, last: Option<Instant>) -> io::Result<T> {
        let told = match last {
            Some(last) => self
                .result
                .recv_timeout(last.saturating_duration_since(Instant::now())),
            None => self.result.recv().map_err(RecvTimeoutError::from),
        };
        told.unwrap_or_else(|cause| {
            Err(match cause {
                RecvTimeoutError::Timeout => ErrorKind::TimedOut.into(),
                RecvTimeoutError::Disconnected => ErrorKind::BrokenPipe.into(),
            })
        })
    }
}

fn everything_of(end: Option<impl Read + Send + 'static>) -> io::Result<Told<Vec<u8>>> {
    let mut end = end.ok_or(ErrorKind::BrokenPipe)?;
    Told::of(move || {
        let mut bytes = Vec::new();
        end.read_to_end(&mut bytes)?;
        Ok(bytes)
    })
}

struct Started {
    child: Child,
    given: Told<()>,
    answer: Told<Vec<u8>>,
    words: Told<Vec<u8>>,
}

impl Started {
    fn of(program: &Path, request: Vec<u8>) -> io::Result<Self> {
        let mut child = Command::new(program)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .creation_flags(WITHOUT_A_CONSOLE)
            .spawn()?;
        let mut input = child.stdin.take().ok_or(ErrorKind::BrokenPipe)?;
        Ok(Self {
            given: Told::of(move || input.write_all(&request))?,
            answer: everything_of(child.stdout.take())?,
            words: everything_of(child.stderr.take())?,
            child,
        })
    }

    fn give_up(&mut self, cause: io::Error) -> Failure {
        if let Err(cause) = self.child.kill().and_then(|()| self.child.wait()) {
            return Failure::CutShort(cause);
        }
        if cause.kind() == ErrorKind::TimedOut {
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
    let mut started = Started::of(program, request.to_vec()).map_err(Failure::NotStarted)?;
    let words = started
        .words
        .by(last)
        .map_err(|cause| started.give_up(cause))?;
    let answer = started
        .answer
        .by(last)
        .map_err(|cause| started.give_up(cause))?;
    let status = started.child.wait().map_err(Failure::CutShort)?;
    if status.success() {
        started.given.by(last).map_err(Failure::CutShort)?;
        Ok(answer)
    } else {
        let words = String::from_utf8_lossy(&words).trim_end().to_owned();
        Err(Failure::told_by(status, words))
    }
}
