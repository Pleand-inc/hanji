use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, ChildStdout, Command, ExitStatus, Stdio};

use hanji_engine::terminal::Failure;
use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
use rustix::process::{Pid, Signal, kill_process_group};

use super::form::{PlaceOfAScreen, StateToRead, Unread};
use super::refusal::Refusal;
use super::shared::Shared;
use crate::serving::engine::Engine;
use crate::serving::kept_engine::at_the_border;

pub const TRIAL: &str = "--trial";

const PIECE: usize = 256;
const MOST_BYTES_OF_AN_ANSWER: usize = 1_024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    Read,
    StateNotRead,
    NoMemory,
}

impl Answer {
    const EVERY: [Self; 3] = [Self::Read, Self::StateNotRead, Self::NoMemory];

    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::StateNotRead => "state-not-read",
            Self::NoMemory => "no-memory",
        }
    }

    fn told_by(said: &[u8]) -> Option<Self> {
        Self::EVERY
            .into_iter()
            .find(|answer| said.trim_ascii() == answer.word().as_bytes())
    }
}

impl From<&Unread> for Answer {
    fn from(unread: &Unread) -> Self {
        match unread {
            Unread::OfAnotherForm(_) | Unread::Damaged | Unread::Refused(_) => Self::StateNotRead,
            Unread::NoMemory(_) => Self::NoMemory,
        }
    }
}

pub fn engine_in<E: Engine>(
    state: &StateToRead,
    place: &PlaceOfAScreen,
) -> Result<Option<E>, Answer> {
    if place.is_empty() {
        return Ok(None);
    }
    let screen = state
        .screen_at(place)
        .map_err(|unread| Answer::from(&unread))?;
    match at_the_border(|| E::read_the_state(&screen)) {
        Ok(Ok(engine)) => Ok(Some(engine)),
        Ok(Err(Failure::NoMemory(_))) => Err(Answer::NoMemory),
        Ok(Err(Failure::StateNotRead | Failure::SizeRefused | Failure::HistoryChanged(_)))
        | Err(_) => Err(Answer::StateNotRead),
    }
}

fn read_whole<E: Engine>(state: File) -> Result<(), Answer> {
    let state = StateToRead::of(state).map_err(|unread| Answer::from(&unread))?;
    if Shared::of_the_form(state.form, &state.shared).is_err() {
        return Err(Answer::StateNotRead);
    }
    state
        .screens
        .iter()
        .try_for_each(|place| engine_in::<E>(&state, place).map(drop))
}

#[must_use]
pub fn try_the_state<E: Engine>(state: File) -> Answer {
    match read_whole::<E>(state) {
        Ok(()) => Answer::Read,
        Err(answer) => answer,
    }
}

#[derive(Debug)]
pub struct Trial {
    child: Child,
    says: Option<ChildStdout>,
    said: Vec<u8>,
}

impl Trial {
    pub fn begin(program: &Path, state: &File) -> io::Result<Self> {
        let mut child = Command::new(program)
            .arg(TRIAL)
            .stdin(state.try_clone()?)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()?;
        let trial = Self {
            says: child.stdout.take(),
            child,
            said: Vec::new(),
        };
        if let Some(says) = &trial.says {
            fcntl_setfl(says, fcntl_getfl(says)? | OFlags::NONBLOCK)?;
        }
        Ok(trial)
    }

    pub fn descriptor(&self) -> Option<BorrowedFd<'_>> {
        self.says.as_ref().map(AsFd::as_fd)
    }

    fn hear(&mut self) {
        let mut piece = [0; PIECE];
        while let Some(says) = &mut self.says {
            match says.read(&mut piece) {
                Ok(count) if count > 0 && self.said.len() < MOST_BYTES_OF_AN_ANSWER => {
                    self.said
                        .extend_from_slice(piece.get(..count).unwrap_or_default());
                }
                Err(cause) if cause.kind() == ErrorKind::Interrupted => {}
                Err(cause) if cause.kind() == ErrorKind::WouldBlock => return,
                Ok(_) | Err(_) => self.says = None,
            }
        }
    }

    pub fn outcome(&mut self) -> Option<Result<(), Refusal>> {
        self.hear();
        let ended = match self.child.try_wait() {
            Ok(ended) => ended?,
            Err(_) => return Some(Err(Refusal::TrialFailed)),
        };
        self.hear();
        Some(self.judged(ended))
    }

    fn judged(&self, ended: ExitStatus) -> Result<(), Refusal> {
        match Answer::told_by(&self.said).filter(|_| ended.success()) {
            Some(Answer::Read) => Ok(()),
            Some(Answer::StateNotRead) => Err(Refusal::StateNotRead),
            Some(Answer::NoMemory) => Err(Refusal::NoMemory),
            None => Err(Refusal::TrialFailed),
        }
    }
}

impl Drop for Trial {
    fn drop(&mut self) {
        kill_process_group(Pid::from_child(&self.child), Signal::KILL).unwrap_or_else(drop);
        self.child.wait().map_or_else(drop, drop);
    }
}

#[cfg(test)]
mod tests {
    use super::Answer;

    #[test]
    fn an_answer_is_told_by_its_word_alone() {
        for answer in Answer::EVERY {
            let line = format!("{}\n", answer.word());
            assert_eq!(Answer::told_by(line.as_bytes()), Some(answer));
        }
        assert_eq!(Answer::told_by(b""), None);
        assert_eq!(Answer::told_by(b"read it"), None);
    }
}
