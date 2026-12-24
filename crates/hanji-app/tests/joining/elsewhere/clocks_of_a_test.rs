#![cfg(test)]

use std::env::temp_dir;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hanji_holder::carrier;
use hanji_holder::serving::Clocks;

pub struct LeadOfTheClocks {
    time: Duration,
}

fn file_of_this_test() -> PathBuf {
    let test = thread::current().id();
    temp_dir().join(format!("hanji-lead-{}-{test:?}", process::id()))
}

fn lead() -> Duration {
    fs::read_to_string(file_of_this_test())
        .map_or_default(|milliseconds| Duration::from_millis(milliseconds.parse().unwrap()))
}

pub fn milliseconds() -> u64 {
    carrier::now() + u64::try_from(lead().as_millis()).unwrap()
}

pub fn seconds() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    (since + lead()).as_secs()
}

pub fn clocks() -> Clocks {
    Clocks {
        seconds_since_1970: seconds,
        milliseconds,
    }
}

impl LeadOfTheClocks {
    pub fn begin() -> Self {
        let none = Self {
            time: Duration::ZERO,
        };
        none.is_told();
        none
    }

    fn is_told(&self) {
        fs::write(file_of_this_test(), self.time.as_millis().to_string()).unwrap();
    }

    pub fn grows_by(&mut self, time: Duration) {
        self.time += time;
        self.is_told();
    }
}

impl Drop for LeadOfTheClocks {
    fn drop(&mut self) {
        fs::remove_file(file_of_this_test()).unwrap_or_default();
    }
}
