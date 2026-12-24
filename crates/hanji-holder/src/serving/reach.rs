use std::time::{SystemTime, UNIX_EPOCH};

use rustls::ClientConfig;
use rustls::pki_types::InvalidDnsNameError;

use crate::carrier::{self, Relay, trust_of_the_system};
use crate::enclave::Enclave;

const PORT_OF_THE_RELAY: u16 = 443;

#[derive(Clone, Copy, Debug)]
pub struct Clocks {
    pub seconds_since_1970: fn() -> u64,
    pub milliseconds: fn() -> u64,
}

fn seconds_since_1970() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

impl Default for Clocks {
    fn default() -> Self {
        Self {
            seconds_since_1970,
            milliseconds: carrier::now,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Reach {
    pub relay: Relay,
    pub tls: ClientConfig,
    pub enclave: Enclave,
    pub clocks: Clocks,
}

#[derive(Debug)]
pub enum NoReach {
    RelayNotNamed,
    NotTheNameOfARelay(InvalidDnsNameError),
    NoTls(rustls::Error),
}

impl NoReach {
    pub(super) const fn result(&self) -> &'static str {
        match self {
            Self::RelayNotNamed => "relay-not-named",
            Self::NotTheNameOfARelay(_) => "not-the-name-of-a-relay",
            Self::NoTls(_) => "no-tls",
        }
    }
}

impl Reach {
    pub fn over(host: Option<&str>, enclave: Enclave) -> Result<Self, NoReach> {
        let host = host.ok_or(NoReach::RelayNotNamed)?;
        Ok(Self {
            relay: Relay::at(host, PORT_OF_THE_RELAY).map_err(NoReach::NotTheNameOfARelay)?,
            tls: trust_of_the_system().map_err(NoReach::NoTls)?,
            enclave,
            clocks: Clocks::default(),
        })
    }
}
