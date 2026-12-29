#![cfg(test)]

use std::env::temp_dir;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::thread;

use hanji_holder::carrier::Relay;
use hanji_holder::serving::{NoWay, WayToARelay};
use hanji_protocol::relay::RelayHost;
use rustls::crypto::aws_lc_rs::default_provider;
use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;
use rustls::{ClientConfig, RootCertStore};

pub const NAME_OF_THE_RELAY: &str = "relay.example.org";
pub const NAME_OF_THE_OTHER_RELAY: &str = "other.example.org";

pub struct NamedRelays {
    pub ports: [(&'static str, u16); 2],
}

fn file_of_this_test() -> PathBuf {
    let test = thread::current().id();
    temp_dir().join(format!("hanji-relays-{}-{test:?}", process::id()))
}

fn trust_in(authority: &Path) -> ClientConfig {
    let mut authorities = RootCertStore::empty();
    authorities
        .add(CertificateDer::from_pem_file(authority).unwrap())
        .unwrap();
    ClientConfig::builder_with_provider(default_provider().into())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(authorities)
        .with_no_client_auth()
}

pub fn way_to(host: &RelayHost) -> Result<WayToARelay, NoWay> {
    let named = fs::read_to_string(file_of_this_test()).unwrap();
    let (authority, relays) = named.split_once('\n').unwrap();
    let port = relays.lines().find_map(|line| {
        let (name, port) = line.split_once(' ')?;
        (RelayHost::named_by(name).as_ref() == Some(host)).then(|| port.parse().unwrap())
    });
    Ok(WayToARelay {
        relay: Relay::at("localhost", port.unwrap()).map_err(NoWay::NotTheNameOfARelay)?,
        tls: trust_in(Path::new(authority)),
    })
}

impl NamedRelays {
    pub fn are_verified_by(&self, authority: &Path) {
        let relays = self.ports.map(|(name, port)| format!("{name} {port}\n"));
        let text = format!("{}\n{}", authority.display(), relays.concat());
        fs::write(file_of_this_test(), text).unwrap();
    }
}

impl Drop for NamedRelays {
    fn drop(&mut self) {
        fs::remove_file(file_of_this_test()).unwrap_or_default();
    }
}
