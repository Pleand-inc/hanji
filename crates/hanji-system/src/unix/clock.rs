use std::time::Duration;

use nix::libc::CLOCK_UPTIME_RAW;
use nix::time::ClockId as AnyClock;
use rustix::time::{ClockId, clock_gettime};

#[must_use]
pub fn time_awake() -> Duration {
    AnyClock::from_raw(CLOCK_UPTIME_RAW)
        .now()
        .map_or(Duration::ZERO, Duration::from)
}

#[must_use]
pub fn time_with_the_sleep() -> Duration {
    Duration::try_from(clock_gettime(ClockId::Monotonic)).unwrap_or_default()
}
