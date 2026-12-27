use std::time::Duration;

use rustix::time::{ClockId, clock_gettime};

#[must_use]
pub fn time_with_the_sleep() -> Duration {
    Duration::try_from(clock_gettime(ClockId::Monotonic)).unwrap_or_default()
}
