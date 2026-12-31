use std::io;
use std::time::Duration;

use winsafe::{
    FILETIME, FileTimeToSystemTime, GetTickCount64, QueryUnbiasedInterruptTime,
    SystemTimeToTzSpecificLocalTime,
};

use crate::{Failure, LocalTime};

const NANOSECONDS_OF_A_STEP: u64 = 100;
const STEPS_IN_A_SECOND: u64 = 10_000_000;
const SECONDS_FROM_1601_TO_1970: u64 = 11_644_473_600;

#[must_use]
pub fn time_awake() -> Duration {
    let steps = QueryUnbiasedInterruptTime().unwrap_or_default();
    Duration::from_nanos(steps.saturating_mul(NANOSECONDS_OF_A_STEP))
}

#[must_use]
pub fn time_with_the_sleep() -> Duration {
    Duration::from_millis(GetTickCount64())
}

pub fn local_time(seconds_since_1970: u64) -> Result<LocalTime, Failure> {
    let steps = seconds_since_1970
        .saturating_add(SECONDS_FROM_1601_TO_1970)
        .saturating_mul(STEPS_IN_A_SECOND);
    let time = FileTimeToSystemTime(&FILETIME::from(steps))
        .and_then(|time| SystemTimeToTzSpecificLocalTime(None, &time))
        .map_err(|cause| io::Error::other(cause.to_string()))?;
    Ok(LocalTime {
        year: time.wYear,
        month: time.wMonth,
        day: time.wDay,
        hour: time.wHour,
        minute: time.wMinute,
    })
}
