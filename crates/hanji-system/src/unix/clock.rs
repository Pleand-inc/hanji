use std::io;
use std::process::Command;
use std::time::Duration;

use nix::libc::CLOCK_UPTIME_RAW;
use nix::time::ClockId as AnyClock;
use rustix::time::{ClockId, clock_gettime};

use crate::{Failure, LocalTime};

const PROGRAM_OF_THE_TIME: &str = "/bin/date";
const PARTS_OF_A_TIME: &str = "+%Y %m %d %H %M";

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

pub fn local_time(seconds_since_1970: u64) -> Result<LocalTime, Failure> {
    let output = Command::new(PROGRAM_OF_THE_TIME)
        .args(["-r", &seconds_since_1970.to_string(), PARTS_OF_A_TIME])
        .output()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let parts = text
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<Vec<u16>, _>>()
        .map_err(io::Error::other)?;
    let [year, month, day, hour, minute] = parts[..] else {
        return Err(io::Error::other(format!("{text:?} is no time")).into());
    };
    Ok(LocalTime {
        year,
        month,
        day,
        hour,
        minute,
    })
}
