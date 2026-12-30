use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use hanji_protocol::kind::FIRST_VERSION_WITH_A_NAMED_DISTRIBUTION;
use hanji_protocol::numbers::TerminalNumber;
use hanji_system::Endpoint;

use super::limits::MOST_WAITING_REFUSALS;
use super::line::Line;
use super::pending::Pending;
use super::shown::Shown;

const LONGEST_WAIT_FOR_A_MESSAGE: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    ThisComputer,
    AnotherDevice,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stand {
    BeforeItsFirstMessage { until: Instant },
    Reporting { until: Instant, version: u16 },
    Attached { version: u16 },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hearing {
    Heard,
    #[cfg(unix)]
    HeldForAHandover,
    #[cfg(unix)]
    AskedForAHandover,
}

#[derive(Debug)]
pub struct Connection {
    pub line: Line,
    pub origin: Origin,
    pub stand: Stand,
    pub hearing: Hearing,
    pub has_unread_messages: bool,
    pub handled_messages: u64,
    pub unanswered_requests: usize,
    pub pending: Pending,
    pub shown: Vec<Shown>,
    pub asked_for_the_quick_terminal: bool,
    pub refusals_with_input_full: BTreeMap<TerminalNumber, u64>,
}

impl Stand {
    pub fn reports_from(now: Instant, version: u16) -> Self {
        Self::Reporting {
            until: now + LONGEST_WAIT_FOR_A_MESSAGE,
            version,
        }
    }

    pub fn until(self) -> Option<Instant> {
        match self {
            Self::BeforeItsFirstMessage { until } | Self::Reporting { until, .. } => Some(until),
            Self::Attached { .. } => None,
        }
    }
}

impl Connection {
    pub fn over(endpoint: Endpoint, origin: Origin, now: Instant) -> Self {
        Self {
            line: Line::over(endpoint),
            origin,
            stand: Stand::BeforeItsFirstMessage {
                until: now + LONGEST_WAIT_FOR_A_MESSAGE,
            },
            hearing: Hearing::Heard,
            has_unread_messages: false,
            handled_messages: 0,
            unanswered_requests: 0,
            pending: Pending::default(),
            shown: Vec::new(),
            asked_for_the_quick_terminal: false,
            refusals_with_input_full: BTreeMap::new(),
        }
    }

    pub fn is_attached(&self) -> bool {
        match self.stand {
            Stand::Attached { .. } => true,
            Stand::BeforeItsFirstMessage { .. } | Stand::Reporting { .. } => false,
        }
    }

    pub fn is_told_of_distributions(&self) -> bool {
        match self.stand {
            Stand::Attached { version } => version >= FIRST_VERSION_WITH_A_NAMED_DISTRIBUTION,
            Stand::BeforeItsFirstMessage { .. } | Stand::Reporting { .. } => false,
        }
    }

    #[cfg(unix)]
    fn is_before_its_first_message(&self) -> bool {
        match self.stand {
            Stand::BeforeItsFirstMessage { .. } => true,
            Stand::Reporting { .. } | Stand::Attached { .. } => false,
        }
    }

    fn may_speak(&self) -> bool {
        #[cfg(unix)]
        if self.hearing == Hearing::HeldForAHandover {
            return self.is_before_its_first_message();
        }
        self.hearing == Hearing::Heard
    }

    pub fn is_heard(&self) -> bool {
        self.may_speak() && self.pending.count_of_refusals() < MOST_WAITING_REFUSALS
    }

    #[cfg(unix)]
    pub fn is_heard_again(&mut self, now: Instant) {
        self.hearing = Hearing::Heard;
        self.has_unread_messages = true;
        match self.stand {
            Stand::Reporting { version, .. } => self.stand = Stand::reports_from(now, version),
            Stand::BeforeItsFirstMessage { .. } | Stand::Attached { .. } => {}
        }
    }

    #[cfg(unix)]
    pub fn waits_for_an_answer(&self) -> bool {
        self.pending.holds_an_answer()
    }

    pub fn shown(&mut self, terminal: TerminalNumber) -> Option<&mut Shown> {
        self.shown
            .iter_mut()
            .find(|shown| shown.terminal == terminal)
    }

    pub fn shows(&self, terminal: TerminalNumber) -> bool {
        self.shown.iter().any(|shown| shown.terminal == terminal)
    }

    pub fn terminal_is_gone(&mut self, terminal: TerminalNumber) {
        self.shown.retain(|shown| shown.terminal != terminal);
        self.pending.forget(terminal);
        self.refusals_with_input_full.remove(&terminal);
    }

    pub fn wakes_at(&self) -> Option<Instant> {
        self.stand
            .until()
            .filter(|_| self.may_speak())
            .into_iter()
            .chain(self.line.is_given_up_at())
            .min()
    }
}
