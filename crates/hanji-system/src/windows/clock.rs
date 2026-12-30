use std::time::Duration;

use winsafe::{GetTickCount64, QueryUnbiasedInterruptTime};

const NANOSECONDS_OF_A_STEP: u64 = 100;

#[must_use]
pub fn time_awake() -> Duration {
    let steps = QueryUnbiasedInterruptTime().unwrap_or_default();
    Duration::from_nanos(steps.saturating_mul(NANOSECONDS_OF_A_STEP))
}

#[must_use]
pub fn time_with_the_sleep() -> Duration {
    Duration::from_millis(GetTickCount64())
}
