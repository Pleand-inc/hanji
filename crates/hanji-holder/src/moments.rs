use std::time::{Duration, Instant};

use hanji_system::time_with_the_sleep;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Moment {
    Before { milliseconds: u64 },
    After { milliseconds: u64 },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct WrittenAt(u64);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Moments {
    present: Instant,
}

fn milliseconds_of(time: Duration) -> u64 {
    u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
}

impl WrittenAt {
    #[must_use]
    pub fn now() -> Self {
        Self(milliseconds_of(time_with_the_sleep()))
    }

    fn passed(self) -> Duration {
        Duration::from_millis(Self::now().0.saturating_sub(self.0))
    }
}

impl Moments {
    #[must_use]
    pub const fn seen_from(present: Instant) -> Self {
        Self { present }
    }

    #[must_use]
    pub fn of_a_state(written: WrittenAt, now: Instant) -> Self {
        Self::seen_from(now.checked_sub(written.passed()).unwrap_or(now))
    }

    #[must_use]
    pub fn written(self, instant: Instant) -> Moment {
        match instant.checked_duration_since(self.present) {
            Some(later) => Moment::After {
                milliseconds: milliseconds_of(later),
            },
            None => Moment::Before {
                milliseconds: milliseconds_of(self.present.saturating_duration_since(instant)),
            },
        }
    }

    #[must_use]
    pub fn read(self, moment: Moment) -> Instant {
        let read = match moment {
            Moment::Before { milliseconds } => self
                .present
                .checked_sub(Duration::from_millis(milliseconds)),
            Moment::After { milliseconds } => self
                .present
                .checked_add(Duration::from_millis(milliseconds)),
        };
        read.unwrap_or(self.present)
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::Moments;

    #[test]
    fn a_moment_keeps_its_distance_to_another_present() {
        let before = Instant::now();
        let after = before + Duration::from_secs(60);
        for distance in [Duration::ZERO, Duration::from_millis(1_500)] {
            let earlier = before.checked_sub(distance).unwrap();
            let past = Moments::seen_from(before).written(earlier);
            let future = Moments::seen_from(before).written(before + distance);
            assert_eq!(
                Moments::seen_from(after).read(past),
                after.checked_sub(distance).unwrap()
            );
            assert_eq!(Moments::seen_from(after).read(future), after + distance);
        }
    }
}
