#![cfg(test)]

use std::env;
use std::fs;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
#[cfg(unix)]
use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};
use std::process::{self, Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use hanji_holder::serving::{socket_for_acts_in, socket_for_viewers_in};
use hanji_system::Endpoint;
#[cfg(unix)]
use rustix::process::getuid;
use serde::Deserialize;

use crate::app::App;
use crate::certificates::certificates_in;
use crate::enclave_of_a_test::EnclaveOfATest;
use crate::on_this_system::starts_alone;
use crate::plan::{
    FOLDER_OF_THE_TEST, LEAD_OF_THE_CLOCKS, NAME_OF_THE_RELAY, NETWORK, PLAN, Plan,
    RECORDS_ARE_NOT_READ, TRUST_DOES_NOT_RETURN,
};
use crate::relay_of_a_test::RelayOfATest;
use crate::way::Way;

pub const PATIENCE: Duration = Duration::from_mins(1);

const HOLDER: &str = env!("CARGO_BIN_EXE_hanji-holder-that-others-reach");
const PAUSE: Duration = Duration::from_millis(5);
#[cfg(unix)]
const MESSAGE_OF_AN_ADDRESS_THAT_CAME: &[u8] = &[4, 0, 5, 0x0c];

#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
pub struct AccessLine {
    pub event: String,
    pub device: Option<String>,
    pub name: Option<String>,
    pub unknown: Option<String>,
    pub reason: String,
    pub count: u64,
}

pub struct World {
    pub base: PathBuf,
    pub plan: Plan,
    pub relay: RelayOfATest,
    pub other_relay: RelayOfATest,
    pub enclave: EnclaveOfATest,
    pub program: PathBuf,
    holder: Option<Child>,
    lead: Duration,
}

pub fn seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

pub fn wait_until(what: &str, mut is_so: impl FnMut() -> bool) {
    let began = Instant::now();
    while !is_so() {
        assert!(began.elapsed() < PATIENCE, "waited for {what}");
        thread::sleep(PAUSE);
    }
}

fn short_enough_for_a_socket(name: &str) -> String {
    let hasher = BuildHasherDefault::<DefaultHasher>::default();
    format!("{:x}", hasher.hash_one(name))
}

impl World {
    pub fn planned(name: &str) -> Self {
        let temporary = fs::canonicalize(env::temp_dir()).unwrap();
        let name = short_enough_for_a_socket(name);
        let base = temporary.join(format!("ht-{}-{name}", process::id()));
        fs::create_dir_all(&base).unwrap();
        let certificates = certificates_in(&base.join("certificates"));
        let other_relay = RelayOfATest::with(certificates.clone());
        let relay = RelayOfATest::with(certificates);
        let enclave = EnclaveOfATest::in_folder(&base);
        let plan = Plan {
            #[cfg(unix)]
            user: getuid().as_raw(),
            folder: base.join("held"),
            log: base.join("logs/holder.log"),
            #[cfg(unix)]
            caffeinate: base.join("caffeinate"),
            port_of_the_relay: relay.port,
            port_of_the_other_relay: other_relay.port,
            authority_of_the_relay: relay.authority.clone(),
            enclave: enclave.program.clone(),
        };
        let world = Self {
            base,
            plan,
            relay,
            other_relay,
            enclave,
            program: HOLDER.into(),
            holder: None,
            lead: Duration::ZERO,
        };
        fs::create_dir(&world.plan.folder).unwrap();
        world.keeps_the_relay(&format!(
            r#"{{ "form": 1, "relay": "{NAME_OF_THE_RELAY}" }}"#
        ));
        world
    }

    pub fn without_a_relay(name: &str) -> Self {
        let mut world = Self::planned(name);
        fs::remove_file(world.file_of_the_relay()).unwrap();
        world.start();
        world
    }

    pub fn keeps_the_relay(&self, text: &str) {
        fs::write(self.file_of_the_relay(), text).unwrap();
    }

    pub fn file_of_the_relay(&self) -> PathBuf {
        self.plan.folder.join("relay.json")
    }

    pub fn named(name: &str) -> Self {
        let mut world = Self::planned(name);
        world.start();
        world
    }

    pub fn is_reached_through(&mut self, relay: RelayOfATest) {
        self.plan.port_of_the_relay = relay.port;
        self.plan
            .authority_of_the_relay
            .clone_from(&relay.authority);
        self.relay = relay;
    }

    pub fn door_for_viewers(&self) -> PathBuf {
        socket_for_viewers_in(&self.plan.folder)
    }

    pub fn door_for_acts(&self) -> PathBuf {
        socket_for_acts_in(&self.plan.folder)
    }

    pub fn process_of_the_holder(&self) -> i32 {
        self.holder.as_ref().unwrap().id().try_into().unwrap()
    }

    #[cfg(unix)]
    pub fn a_new_version_lies_ready(&self) {
        fs::copy(&self.program, self.plan.folder.join("hanji-holder.next")).unwrap();
    }

    pub fn start(&mut self) {
        self.begins_to_start();
        self.waits_until_it_listens();
    }

    pub fn waits_until_it_listens(&self) {
        wait_until("a holder that listens", || self.listens());
    }

    pub fn listens(&self) -> bool {
        Endpoint::connect(&self.door_for_viewers()).is_ok()
    }

    pub fn holder_of_its_plan(&self) -> Command {
        let mut holder = starts_alone(&self.program);
        holder
            .env(PLAN, serde_json::to_string(&self.plan).unwrap())
            .env(FOLDER_OF_THE_TEST, &self.base)
            .stdin(Stdio::piped())
            .stdout(Stdio::null());
        holder
    }

    pub fn begins_to_start(&mut self) {
        self.holder = Some(self.holder_of_its_plan().spawn().unwrap());
    }

    pub fn kill(&mut self) {
        let mut holder = self.holder.take().unwrap();
        holder.kill().unwrap();
        holder.wait().unwrap();
    }

    fn end(&mut self) {
        if let Some(mut holder) = self.holder.take() {
            drop(holder.stdin.take());
            holder.wait().unwrap_or_default();
        }
    }

    pub fn start_again(&mut self) {
        self.end();
        self.start();
    }

    pub fn app(&self) -> App {
        App::over(Way::to(&self.door_for_acts(), PATIENCE))
    }

    fn wake(&self) {
        self.listens();
    }

    pub fn holds(&self, name: &str) {
        fs::write(self.base.join(name), "").unwrap();
        self.wake();
    }

    pub fn holds_no_longer(&self, name: &str) {
        fs::remove_file(self.base.join(name)).unwrap();
    }

    #[cfg(windows)]
    pub fn the_network_changes(&self) {
        fs::write(self.base.join(NETWORK), "").unwrap();
    }

    #[cfg(unix)]
    pub fn the_network_changes(&self) {
        UnixDatagram::unbound()
            .unwrap()
            .send_to(MESSAGE_OF_AN_ADDRESS_THAT_CAME, self.base.join(NETWORK))
            .unwrap();
    }

    pub fn time_passes(&mut self, time: Duration) {
        self.lead += time;
        let beside = self.base.join("next-lead");
        fs::write(&beside, self.lead.as_secs().to_string()).unwrap();
        fs::rename(beside, self.base.join(LEAD_OF_THE_CLOCKS)).unwrap();
        self.wake();
    }

    pub fn file_of_the_trust(&self, name: &str) -> PathBuf {
        self.plan.folder.join("trust").join(name)
    }

    pub fn text_of_the_log(&self) -> String {
        fs::read_to_string(&self.plan.log).unwrap_or_default()
    }

    pub fn access_log(&self) -> Vec<AccessLine> {
        let path: &Path = &self.plan.log;
        fs::read_to_string(path.with_file_name("access.log"))
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    pub fn waits_for_the_access_log(
        &self,
        what: &str,
        is_it: impl Fn(&AccessLine) -> bool,
    ) -> AccessLine {
        wait_until(what, || self.access_log().iter().any(&is_it));
        self.access_log().into_iter().find(is_it).unwrap()
    }
}

impl Drop for World {
    fn drop(&mut self) {
        for name in [RECORDS_ARE_NOT_READ, TRUST_DOES_NOT_RETURN] {
            fs::remove_file(self.base.join(name)).unwrap_or_default();
        }
        self.end();
        fs::remove_dir_all(&self.base).unwrap_or_default();
    }
}
