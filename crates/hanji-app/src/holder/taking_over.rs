use std::time::{Duration, Instant};

use hanji_protocol::closing::Reason;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::purpose::Purpose;

use crate::holder::installation::Installation;
use crate::holder::line::Line;

const TIME_BETWEEN_TWO_REQUESTS: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    GoesOn,
    TakesOver,
    WasRefused,
}

#[derive(Debug)]
pub struct TakingOver {
    line: Option<Line>,
    asks_at: Instant,
}

fn numbers_of(version: &str) -> Option<[u64; 3]> {
    let mut numbers = version.splitn(3, '.').map(|number| number.parse().ok());
    Some([numbers.next()??, numbers.next()??, numbers.next()??])
}

#[must_use]
pub fn is_newer(version: &str, other: &str) -> bool {
    numbers_of(version)
        .zip(numbers_of(other))
        .is_some_and(|(version, other)| version > other)
}

impl TakingOver {
    #[must_use]
    pub fn from(now: Instant) -> Self {
        Self {
            line: None,
            asks_at: now,
        }
    }

    #[must_use]
    pub fn line(&self) -> Option<&Line> {
        self.line.as_ref()
    }

    #[must_use]
    pub fn next_change(&self) -> Option<Instant> {
        self.line.is_none().then_some(self.asks_at)
    }

    pub fn advance(
        &mut self,
        (installation, version): (&Installation, &str),
        now: Instant,
    ) -> Outcome {
        let Some(line) = &mut self.line else {
            if now >= self.asks_at {
                let asked =
                    Line::to_the_socket(&installation.socket(), (Purpose::TakeOver, version));
                match asked {
                    Ok(line) => self.line = Some(line),
                    Err(failure) => {
                        eprintln!("hanji-app: a handover was not asked for: {failure}");
                        return Outcome::WasRefused;
                    }
                }
            }
            return Outcome::GoesOn;
        };
        line.move_what_can_move();
        loop {
            match line.told() {
                Ok(Some(FromHolder::Closing(closing))) if closing.reason == Reason::Busy => {
                    self.line = None;
                    self.asks_at = now + TIME_BETWEEN_TWO_REQUESTS;
                    return Outcome::GoesOn;
                }
                Ok(Some(FromHolder::Closing(closing))) if closing.reason == Reason::HandedOver => {
                    return Outcome::TakesOver;
                }
                Ok(Some(FromHolder::Closing(closing))) => {
                    eprintln!("hanji-app: the handover was refused: {}", closing.reason);
                    return Outcome::WasRefused;
                }
                Ok(Some(_)) => {}
                Ok(None) if line.is_ended() => return Outcome::WasRefused,
                Ok(None) => return Outcome::GoesOn,
                Err(failure) => {
                    eprintln!("hanji-app: {failure}");
                    return Outcome::WasRefused;
                }
            }
        }
    }
}
