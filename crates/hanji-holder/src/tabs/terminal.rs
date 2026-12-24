use std::time::Instant;

use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::{End, State};

use super::reaction::Asker;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Life {
    NotStarted,
    Running { since: Instant },
    Ended(End),
}

#[derive(Debug, Default)]
pub struct Starting {
    pub askers: Vec<Asker>,
    pub program: Option<String>,
    pub session_to_use: Option<String>,
}

#[derive(Debug)]
pub struct Terminal {
    pub number: TerminalNumber,
    pub life: Life,
    pub starting: Option<Starting>,
}

impl Terminal {
    pub fn new(number: TerminalNumber) -> Self {
        Self {
            number,
            life: Life::NotStarted,
            starting: None,
        }
    }

    pub fn state(&self) -> State {
        if self.starting.is_some() {
            return State::Starting;
        }
        match self.life {
            Life::NotStarted => State::NotStarted,
            Life::Running { .. } => State::Running,
            Life::Ended(end) => State::Ended(end),
        }
    }

    pub fn is_running(&self) -> bool {
        match self.life {
            Life::Running { .. } => true,
            Life::NotStarted | Life::Ended(_) => false,
        }
    }

    pub fn ran_before(&self) -> bool {
        self.life != Life::NotStarted
    }

    pub fn lets_wait_for_its_start(&mut self, asker: Asker) -> bool {
        self.starting
            .as_mut()
            .map(|starting| starting.askers.push(asker))
            .is_some()
    }

    pub fn runs(&mut self, now: Instant) -> Starting {
        self.life = Life::Running { since: now };
        self.starting.take().unwrap_or_default()
    }
}
