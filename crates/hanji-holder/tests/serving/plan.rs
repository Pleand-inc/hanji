use std::path::PathBuf;
use std::time::Duration;

use hanji_holder::programs::Person;
use nix::time::ClockId;
use serde::{Deserialize, Serialize};

pub const PLAN: &str = "TEST_PLAN";
pub const FOLDER_OF_THE_TEST: &str = "TEST_FOLDER";
pub const SOCKET_FOR_DEVICES: &str = "devices";

pub const LEAD_OF_THE_CLOCK: &str = "lead-of-the-clock";
pub const IS_OPEN_TO_OTHERS: &str = "is-open-to-others";
pub const NO_MEMORY_FOR_A_TERMINAL: &str = "no-memory-for-a-terminal";
pub const NO_MEMORY_FOR_A_SIZE: &str = "no-memory-for-a-size";
pub const NO_MEMORY_FOR_A_HISTORY: &str = "no-memory-for-a-history";
pub const NO_MEMORY_FOR_A_SCREEN: &str = "no-memory-for-a-screen";
pub const A_SCREEN_GOT_NO_MEMORY: &str = "a-screen-got-no-memory";
pub const RECORDS_FIND_NO_ROOM: &str = "records-find-no-room";
pub const RECORDS_DO_NOT_RETURN: &str = "records-do-not-return";
pub const LOG_FINDS_NO_ROOM: &str = "log-finds-no-room";
pub const USER_IS_NOT_LOOKED_UP: &str = "user-is-not-looked-up";

pub const CLOCK_STANDS_STILL: &str = "clock-stands-still";

#[cfg(target_vendor = "apple")]
const CLOCK_OF_AN_INSTANT: ClockId = ClockId::from_raw(nix::libc::CLOCK_UPTIME_RAW);
#[cfg(not(target_vendor = "apple"))]
const CLOCK_OF_AN_INSTANT: ClockId = ClockId::CLOCK_MONOTONIC;

pub fn time_of_an_instant() -> Duration {
    CLOCK_OF_AN_INSTANT
        .now()
        .map_or(Duration::ZERO, Duration::from)
}
pub const HOLDER_RESTS: &str = "holder-rests";
pub const HOLDER_IS_AT_REST: &str = "holder-is-at-rest";

pub const NO_MEMORY_FOR_A_STATE: &str = "no-memory-for-a-state";
pub const NO_MEMORY_IN_A_TRIAL: &str = "no-memory-in-a-trial";
pub const NO_STATE_GETS_WRITTEN: &str = "no-state-gets-written";
pub const SHARED_PART_GETS_DAMAGED: &str = "shared-part-gets-damaged";

pub const WORDS_THAT_MAKE_THE_ENGINE_FAIL: &str = "break-this-engine";

pub const TITLE_OF_A_SCREEN_THAT_GETS_DAMAGED: &str = "damaged after the trial";
pub const TITLE_OF_A_SCREEN_THAT_GETS_NO_MEMORY: &str = "without memory after the trial";
pub const TITLE_OF_A_SCREEN_THAT_IS_READ_SLOWLY: &str = "slow after the trial";
pub const TITLE_OF_A_SCREEN_WITH_A_LARGE_STATE: &str = "large in the state";
pub const BYTES_ADDED_TO_A_LARGE_STATE: usize = 134_217_728;
pub const TITLE_OF_A_SCREEN_THAT_IS_NEVER_WRITTEN: &str = "never written";
pub const STATE_IS_WRITTEN_IN_PART: &str = "state-is-written-in-part";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plan {
    pub folder: PathBuf,
    pub log: PathBuf,
    pub person: Person,
    pub user: u32,
    pub caffeinate: PathBuf,
    pub ps: PathBuf,
    pub lowest_version: u16,
    pub highest_version: u16,
    pub terminals: usize,
    pub viewers: usize,
    pub connections_beside_the_viewers: usize,
}
