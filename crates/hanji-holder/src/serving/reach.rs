use std::time::{SystemTime, UNIX_EPOCH};

use hanji_protocol::relay::RelayHost;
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
pub struct WayToARelay {
    pub relay: Relay,
    pub tls: ClientConfig,
}

#[derive(Debug)]
pub enum NoWay {
    NotTheNameOfARelay(InvalidDnsNameError),
    NoTls(rustls::Error),
}

impl NoWay {
    pub(super) const fn result(&self) -> &'static str {
        match self {
            Self::NotTheNameOfARelay(_) => "not-the-name-of-a-relay",
            Self::NoTls(_) => "no-tls",
        }
    }
}

impl WayToARelay {
    pub fn to(host: &RelayHost) -> Result<Self, NoWay> {
        Ok(Self {
            relay: Relay::at(host.as_written(), PORT_OF_THE_RELAY)
                .map_err(NoWay::NotTheNameOfARelay)?,
            tls: trust_of_the_system().map_err(NoWay::NoTls)?,
        })
    }
}

#[derive(Clone, Debug)]
pub struct Reach {
    pub enclave: Enclave,
    pub clocks: Clocks,
    pub way_to: fn(&RelayHost) -> Result<WayToARelay, NoWay>,
}

impl Reach {
    #[must_use]
    pub fn with(enclave: Enclave) -> Self {
        Self {
            enclave,
            clocks: Clocks::default(),
            way_to: WayToARelay::to,
        }
    }
}
