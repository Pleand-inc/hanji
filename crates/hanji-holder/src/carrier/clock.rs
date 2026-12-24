use std::time::{Duration, Instant};

use rustix::time::{ClockId, clock_gettime};

pub const LONGEST_TIME_BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(500);

const SHORTEST_SLEEP: Duration = Duration::from_secs(1);

fn with_the_sleep() -> Duration {
    Duration::try_from(clock_gettime(ClockId::Monotonic)).unwrap_or_default()
}

#[must_use]
pub fn now() -> u64 {
    u64::try_from(with_the_sleep().as_millis()).unwrap_or(u64::MAX)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sleeps {
    awake: Instant,
    with_the_sleep: Duration,
}

impl Sleeps {
    #[must_use]
    pub fn from_now_on() -> Self {
        Self::seen_at(Instant::now(), with_the_sleep())
    }

    #[must_use]
    pub const fn seen_at(awake: Instant, with_the_sleep: Duration) -> Self {
        Self {
            awake,
            with_the_sleep,
        }
    }

    pub fn the_computer_woke(&mut self) -> bool {
        self.are_followed_by(Self::from_now_on())
    }

    pub fn are_followed_by(&mut self, look: Self) -> bool {
        let awake = look.awake.saturating_duration_since(self.awake);
        let passed = look.with_the_sleep.saturating_sub(self.with_the_sleep);
        *self = look;
        passed.saturating_sub(awake) >= SHORTEST_SLEEP
    }
}
