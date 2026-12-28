#![cfg(test)]
#![cfg(unix)]

use std::env;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use hanji_system::time_with_the_sleep;
use nix::time::ClockId;

const SECONDS: &str = "HANJI_SECONDS_OF_THE_TRIAL";
const BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(100);
const WORTH_A_LINE: Duration = Duration::from_millis(1);

#[cfg(target_vendor = "apple")]
const CLOCK_OF_AN_INSTANT: ClockId = ClockId::from_raw(nix::libc::CLOCK_UPTIME_RAW);
#[cfg(not(target_vendor = "apple"))]
const CLOCK_OF_AN_INSTANT: ClockId = ClockId::CLOCK_MONOTONIC;

fn time_of_an_instant() -> Duration {
    CLOCK_OF_AN_INSTANT
        .now()
        .map_or(Duration::ZERO, Duration::from)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct Apart {
    ahead: Duration,
    behind: Duration,
}

impl Apart {
    fn of(other: Duration, awake: Duration) -> Self {
        Self {
            ahead: other.saturating_sub(awake),
            behind: awake.saturating_sub(other),
        }
    }

    fn moved_since(self, last: Self) -> bool {
        self.ahead.abs_diff(last.ahead) >= WORTH_A_LINE
            || self.behind.abs_diff(last.behind) >= WORTH_A_LINE
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct Look {
    of_the_wall: Apart,
    with_the_sleep: Apart,
    read_as_a_number: Apart,
}

struct Start {
    awake: Instant,
    of_the_wall: SystemTime,
    with_the_sleep: Duration,
    read_as_a_number: Duration,
}

impl Start {
    fn now() -> Self {
        Self {
            awake: Instant::now(),
            of_the_wall: SystemTime::now(),
            with_the_sleep: time_with_the_sleep(),
            read_as_a_number: time_of_an_instant(),
        }
    }

    fn look(&self) -> (Duration, Look) {
        let awake = self.awake.elapsed();
        let of_the_wall = self.of_the_wall.elapsed().unwrap_or_default();
        let with_the_sleep = time_with_the_sleep().saturating_sub(self.with_the_sleep);
        let read_as_a_number = time_of_an_instant().saturating_sub(self.read_as_a_number);
        let look = Look {
            of_the_wall: Apart::of(of_the_wall, awake),
            with_the_sleep: Apart::of(with_the_sleep, awake),
            read_as_a_number: Apart::of(read_as_a_number, awake),
        };
        (awake, look)
    }
}

#[test]
#[ignore = "a trial that a workflow starts with the time to run"]
fn the_clock_of_the_wall_and_the_one_with_the_sleep_are_set_against_the_one_of_an_instant() {
    let seconds = env::var(SECONDS).unwrap().parse().unwrap();
    let longest = Duration::from_secs(seconds);
    let start = Start::now();
    let mut last = Look::default();
    loop {
        thread::sleep(BETWEEN_TWO_LOOKS);
        let (awake, look) = start.look();
        let moved = look.of_the_wall.moved_since(last.of_the_wall)
            || look.with_the_sleep.moved_since(last.with_the_sleep);
        if moved || awake >= longest {
            println!("after {awake:?}: {look:?}");
            last = look;
        }
        if awake >= longest {
            break;
        }
    }
}
