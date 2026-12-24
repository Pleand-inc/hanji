use std::mem;
use std::os::fd::{AsFd, BorrowedFd};

use rustls::ClientConfig;

use super::aside::Standing;
use super::attempt::{Attempt, MILLISECONDS_OF_AN_ATTEMPT, Way};
use super::connection::{Connection, Heard, NotSent};
use super::cut::Cut;
use super::place::{Place, Relay};
use super::waits::Waits;

#[derive(Debug)]
pub enum Happened {
    AttemptBegan,
    Connected,
    Came(Vec<u8>),
    Said(String),
    Cut {
        why: Cut,
        next_attempt_at: Option<u64>,
    },
}

impl From<Heard> for Happened {
    fn from(heard: Heard) -> Self {
        match heard {
            Heard::Frame(frame) => Self::Came(frame),
            Heard::Words(words) => Self::Said(words),
        }
    }
}

#[derive(Debug)]
enum Stage {
    AtRest,
    Waiting { until: u64 },
    Attempting(Attempt),
    Connected(Box<Connection>),
}

#[derive(Debug)]
pub struct Carrier {
    way: Way,
    waits: Waits,
    last_attempt_at: Option<u64>,
    last_report_of_a_wake_at: Option<u64>,
    stage: Stage,
}

fn is_soon_after(before: Option<u64>, now: u64) -> bool {
    before.is_some_and(|before| now < before.saturating_add(MILLISECONDS_OF_AN_ATTEMPT))
}

impl Carrier {
    #[must_use]
    pub fn at_rest(relay: Relay, place: Place, trust: ClientConfig) -> Self {
        Self {
            way: Way {
                relay,
                place,
                trust,
            },
            waits: Waits::default(),
            last_attempt_at: None,
            last_report_of_a_wake_at: None,
            stage: Stage::AtRest,
        }
    }

    fn end(&mut self, why: Cut, next_attempt_at: u64) -> Happened {
        let next_attempt_at = match why {
            Cut::Replaced => None,
            Cut::NotStarted(_)
            | Cut::NameNotFound(_)
            | Cut::NotReached(_)
            | Cut::NotAnswered
            | Cut::NotVerified(_)
            | Cut::NotAsExpected(_)
            | Cut::Refused(_)
            | Cut::Closed(_)
            | Cut::Broken(_)
            | Cut::Silent
            | Cut::Slept => Some(next_attempt_at),
        };
        self.stage = next_attempt_at.map_or(Stage::AtRest, |until| Stage::Waiting { until });
        Happened::Cut {
            why,
            next_attempt_at,
        }
    }

    fn fail(&mut self, why: Cut, now: u64) -> Happened {
        let next_attempt_at = now.saturating_add(self.waits.after_a_failed_attempt());
        self.end(why, next_attempt_at)
    }

    fn attempt(&mut self, now: u64) -> Vec<Happened> {
        self.last_attempt_at = Some(now);
        match Attempt::on(&self.way, now) {
            Ok(attempt) => {
                self.stage = Stage::Attempting(attempt);
                vec![Happened::AttemptBegan]
            }
            Err(cause) => vec![
                Happened::AttemptBegan,
                self.fail(Cut::NotStarted(cause), now),
            ],
        }
    }

    fn attempt_from_the_first_wait(&mut self, now: u64) -> Vec<Happened> {
        self.waits.set_back();
        self.attempt(now)
    }

    fn go_on_with(&mut self, mut connection: Box<Connection>, now: u64) -> Vec<Happened> {
        let (heard, cut) = connection.turn(now);
        let mut happened = heard.into_iter().map(Happened::from).collect::<Vec<_>>();
        match cut {
            None => self.stage = Stage::Connected(connection),
            Some(why) => {
                let wait = self.waits.after_a_connection_of(connection.held_for(now));
                happened.push(self.end(why, now.saturating_add(wait)));
            }
        }
        happened
    }

    fn look_at(&mut self, attempt: Attempt, now: u64) -> Vec<Happened> {
        match attempt.standing() {
            Standing::Done(Ok(socket)) => {
                let connection = Box::new(Connection::over(socket, now));
                let mut happened = vec![Happened::Connected];
                happened.extend(self.go_on_with(connection, now));
                happened
            }
            Standing::Done(Err(why)) => vec![self.fail(why, now)],
            Standing::Working if now < attempt.until() => {
                self.stage = Stage::Attempting(attempt);
                Vec::new()
            }
            Standing::Working | Standing::Lost => vec![self.fail(Cut::NotAnswered, now)],
        }
    }

    pub fn turn(&mut self, now: u64) -> Vec<Happened> {
        match mem::replace(&mut self.stage, Stage::AtRest) {
            Stage::AtRest => Vec::new(),
            Stage::Waiting { until } if now < until => {
                self.stage = Stage::Waiting { until };
                Vec::new()
            }
            Stage::Waiting { .. } => self.attempt(now),
            Stage::Attempting(attempt) => self.look_at(attempt, now),
            Stage::Connected(connection) => self.go_on_with(connection, now),
        }
    }

    pub fn connect(&mut self, now: u64) -> Vec<Happened> {
        match self.stage {
            Stage::AtRest | Stage::Waiting { .. } => self.attempt_from_the_first_wait(now),
            Stage::Attempting(_) => {
                self.waits.set_back();
                Vec::new()
            }
            Stage::Connected(_) => Vec::new(),
        }
    }

    pub fn the_computer_woke(&mut self, now: u64) -> Vec<Happened> {
        let before = self.last_report_of_a_wake_at.replace(now);
        if is_soon_after(before, now) {
            return Vec::new();
        }
        match mem::replace(&mut self.stage, Stage::AtRest) {
            Stage::AtRest => Vec::new(),
            Stage::Waiting { .. } | Stage::Attempting(_) => self.attempt_from_the_first_wait(now),
            Stage::Connected(_) => {
                let mut happened = vec![self.end(Cut::Slept, now)];
                happened.extend(self.attempt_from_the_first_wait(now));
                happened
            }
        }
    }

    pub fn the_network_changed(&mut self, now: u64) -> Vec<Happened> {
        match self.stage {
            Stage::Waiting { .. } if !is_soon_after(self.last_attempt_at, now) => {
                self.attempt_from_the_first_wait(now)
            }
            Stage::AtRest | Stage::Waiting { .. } | Stage::Attempting(_) | Stage::Connected(_) => {
                Vec::new()
            }
        }
    }

    pub fn disconnect(&mut self) {
        match mem::replace(&mut self.stage, Stage::AtRest) {
            Stage::AtRest | Stage::Waiting { .. } | Stage::Attempting(_) => {}
            Stage::Connected(connection) => connection.close(),
        }
    }

    pub fn send(&mut self, frame: Vec<u8>) -> Result<(), NotSent> {
        match &mut self.stage {
            Stage::Connected(connection) => connection.send(frame),
            Stage::AtRest | Stage::Waiting { .. } | Stage::Attempting(_) => {
                Err(NotSent::NotConnected)
            }
        }
    }

    #[must_use]
    pub fn is_connected(&self) -> bool {
        match self.stage {
            Stage::Connected(_) => true,
            Stage::AtRest | Stage::Waiting { .. } | Stage::Attempting(_) => false,
        }
    }

    #[must_use]
    pub fn waits_for_room(&self) -> bool {
        match &self.stage {
            Stage::Connected(connection) => connection.has_unsent(),
            Stage::AtRest | Stage::Waiting { .. } | Stage::Attempting(_) => false,
        }
    }

    #[must_use]
    pub fn descriptor(&self) -> Option<BorrowedFd<'_>> {
        match &self.stage {
            Stage::AtRest | Stage::Waiting { .. } => None,
            Stage::Attempting(attempt) => Some(attempt.as_fd()),
            Stage::Connected(connection) => Some(connection.as_fd()),
        }
    }

    #[must_use]
    pub fn wakes_at(&self) -> Option<u64> {
        match &self.stage {
            Stage::AtRest => None,
            Stage::Waiting { until } => Some(*until),
            Stage::Attempting(attempt) => Some(attempt.until()),
            Stage::Connected(connection) => Some(connection.wakes_at()),
        }
    }
}
