use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub const PLAN: &str = "TEST_PLAN";
pub const FOLDER_OF_THE_TEST: &str = "TEST_FOLDER";

pub const LEAD_OF_THE_CLOCKS: &str = "lead-of-the-clocks";
pub const TRUST_FINDS_NO_ROOM: &str = "trust-finds-no-room";
pub const TRUST_DOES_NOT_RETURN: &str = "trust-does-not-return";
pub const RECORDS_ARE_NOT_READ: &str = "records-are-not-read";
pub const RELAY_FINDS_NO_ROOM: &str = "relay-finds-no-room";
#[cfg(unix)]
pub const IS_HANDED_OVER: &str = "is-handed-over";
pub const NETWORK: &str = "network";

pub const NAME_OF_THE_RELAY: &str = "relay.example.org";
pub const NAME_OF_THE_OTHER_RELAY: &str = "other.example.org";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plan {
    #[cfg(unix)]
    pub user: u32,
    pub folder: PathBuf,
    pub log: PathBuf,
    #[cfg(unix)]
    pub caffeinate: PathBuf,
    pub port_of_the_relay: u16,
    pub port_of_the_other_relay: u16,
    pub authority_of_the_relay: PathBuf,
    pub enclave: PathBuf,
}
