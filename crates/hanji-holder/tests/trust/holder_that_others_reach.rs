#[cfg_attr(unix, path = "holder_on_unix.rs")]
#[cfg_attr(windows, path = "holder_on_windows.rs")]
mod on_this_system;
#[path = "plan.rs"]
mod plan;

use std::env;
use std::fmt;
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use hanji_engine::terminal::Terminal;
use hanji_holder::carrier::{self, Relay};
use hanji_holder::enclave::Enclave;
use hanji_holder::programs::Person;
#[cfg(unix)]
use hanji_holder::programs::helper;
use hanji_holder::records::{Disk, SystemDisk};
use hanji_holder::serving::{
    self, Clocks, Going, Holder, Limits, NoWay, Reach, Settings, WayToARelay,
};
use hanji_protocol::relay::RelayHost;
use hanji_protocol::versions::SPOKEN;
use hanji_system::User;
use rustls::crypto::aws_lc_rs::default_provider;
use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;
use rustls::{ClientConfig, RootCertStore};

use plan::{
    FOLDER_OF_THE_TEST, LEAD_OF_THE_CLOCKS, NAME_OF_THE_OTHER_RELAY, NAME_OF_THE_RELAY, NETWORK,
    PLAN, Plan, RECORDS_ARE_NOT_READ, RELAY_FINDS_NO_ROOM, TRUST_DOES_NOT_RETURN,
    TRUST_FINDS_NO_ROOM,
};

const PAUSE: Duration = Duration::from_millis(5);
const FOLDER_OF_THE_TRUST: &str = "trust";
const FILE_OF_THE_RECORDS: &str = "records.json";
const FILE_BESIDE_THE_RELAY: &str = "relay.json.new";

enum Failure {
    NoPlan(env::VarError),
    PlanNotRead(serde_json::Error),
    NoProgram(io::Error),
    #[cfg(unix)]
    NotStarted(helper::Failure),
    #[cfg(unix)]
    NotTried(io::Error),
    NotServed(serving::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPlan(cause) => write!(formatter, "no plan: {cause}"),
            Self::PlanNotRead(cause) => write!(formatter, "the plan was not read: {cause}"),
            Self::NoProgram(cause) => write!(formatter, "no program: {cause}"),
            #[cfg(unix)]
            Self::NotStarted(cause) => write!(formatter, "not started: {cause}"),
            #[cfg(unix)]
            Self::NotTried(cause) => write!(formatter, "not tried: {cause}"),
            Self::NotServed(cause) => write!(formatter, "not served: {cause}"),
        }
    }
}

fn in_the_folder(name: &str) -> PathBuf {
    env::var_os(FOLDER_OF_THE_TEST)
        .map_or_default(PathBuf::from)
        .join(name)
}

fn is_told(name: &str) -> bool {
    in_the_folder(name).exists()
}

fn wait_while_it_is_told(name: &str) {
    while is_told(name) {
        thread::sleep(PAUSE);
    }
}

fn lead() -> Duration {
    fs::read_to_string(in_the_folder(LEAD_OF_THE_CLOCKS))
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .map_or(Duration::ZERO, Duration::from_secs)
}

fn now() -> Instant {
    Instant::now() + lead()
}

fn milliseconds() -> u64 {
    carrier::now() + lead().as_secs() * 1_000
}

fn seconds_since_1970() -> u64 {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    (since + lead()).as_secs()
}

struct DiskOfATest;

fn is_of_the_trust(path: &Path) -> bool {
    path.parent()
        .is_some_and(|folder| folder.ends_with(FOLDER_OF_THE_TRUST))
}

impl Disk for DiskOfATest {
    fn read(&mut self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        if path.ends_with(FILE_OF_THE_RECORDS) {
            wait_while_it_is_told(RECORDS_ARE_NOT_READ);
        }
        SystemDisk.read(path)
    }

    fn length(&mut self, path: &Path) -> io::Result<Option<u64>> {
        SystemDisk.length(path)
    }

    fn write(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        if is_of_the_trust(path) {
            wait_while_it_is_told(TRUST_DOES_NOT_RETURN);
            if is_told(TRUST_FINDS_NO_ROOM) {
                return Err(ErrorKind::StorageFull.into());
            }
        }
        if path.ends_with(FILE_BESIDE_THE_RELAY) && is_told(RELAY_FINDS_NO_ROOM) {
            return Err(ErrorKind::StorageFull.into());
        }
        SystemDisk.write(path, bytes)
    }

    fn append(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        SystemDisk.append(path, bytes)
    }

    fn synchronise(&mut self, path: &Path) -> io::Result<()> {
        SystemDisk.synchronise(path)
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        SystemDisk.rename(from, to)
    }
}

fn plan() -> Result<Plan, Failure> {
    let text = env::var(PLAN).map_err(Failure::NoPlan)?;
    serde_json::from_str(&text).map_err(Failure::PlanNotRead)
}

fn trust_in(authority: &Path) -> Result<ClientConfig, rustls::Error> {
    let authority = CertificateDer::from_pem_file(authority).map_err(as_a_failure_of_tls)?;
    let mut authorities = RootCertStore::empty();
    authorities.add(authority)?;
    Ok(
        ClientConfig::builder_with_provider(default_provider().into())
            .with_safe_default_protocol_versions()?
            .with_root_certificates(authorities)
            .with_no_client_auth(),
    )
}

fn as_a_failure_of_tls(cause: impl fmt::Display) -> rustls::Error {
    rustls::Error::General(cause.to_string())
}

fn port_of(host: &RelayHost, plan: &Plan) -> Option<u16> {
    [
        (NAME_OF_THE_RELAY, plan.port_of_the_relay),
        (NAME_OF_THE_OTHER_RELAY, plan.port_of_the_other_relay),
    ]
    .into_iter()
    .find_map(|(name, port)| (RelayHost::named_by(name).as_ref() == Some(host)).then_some(port))
}

fn way_to(host: &RelayHost) -> Result<WayToARelay, NoWay> {
    let plan = plan().map_err(|cause| NoWay::NoTls(as_a_failure_of_tls(cause)))?;
    let port = port_of(host, &plan)
        .ok_or_else(|| NoWay::NoTls(as_a_failure_of_tls("a relay of no test")))?;
    Ok(WayToARelay {
        relay: Relay::at("localhost", port).map_err(NoWay::NotTheNameOfARelay)?,
        tls: trust_in(&plan.authority_of_the_relay).map_err(NoWay::NoTls)?,
    })
}

fn reach_of(plan: Plan) -> Reach {
    Reach {
        enclave: Enclave::reached_by(plan.enclave),
        clocks: Clocks {
            seconds_since_1970,
            milliseconds,
        },
        way_to,
    }
}

#[cfg(unix)]
fn user_of(plan: &Plan) -> User {
    User::numbered(plan.user)
}

#[cfg(windows)]
fn user_of(_plan: &Plan) -> User {
    User::of_this_program()
}

fn settings_of(plan: Plan) -> Result<Settings, Failure> {
    Ok(Settings {
        user: user_of(&plan),
        home: person().home,
        folder: plan.folder,
        log: plan.log,
        helper: env::current_exe().map_err(Failure::NoProgram)?,
        environment: env::vars_os().collect(),
        #[cfg(unix)]
        caffeinate: plan.caffeinate,
        ps: cfg!(unix).then(|| "/bin/ps".into()),
        spoken: SPOKEN,
        limits: Limits::default(),
        clock: now,
        ends_with_its_input: true,
        #[cfg(windows)]
        start_at_the_sign_in: None,
        #[cfg(unix)]
        words: Vec::new(),
    })
}

fn person() -> Person {
    Person {
        name: "ada".to_owned(),
        home: env::var_os(FOLDER_OF_THE_TEST).map_or_default(PathBuf::from),
        shell: "/bin/zsh".into(),
    }
}

fn act() -> Result<(), Failure> {
    on_this_system::done_for_a_word()
        .unwrap_or_else(|| serve(Holder::begin(settings_of(plan()?)?, DiskOfATest)))
}

fn serve(begun: Result<Holder<Terminal>, serving::Failure>) -> Result<(), Failure> {
    let mut holder = begun.map_err(Failure::NotServed)?;
    holder.reaches_others_by(reach_of(plan()?));
    holder.watches_the_network(on_this_system::network_that_changes_at(&in_the_folder(
        NETWORK,
    )));
    #[cfg(unix)]
    let mut was_handed_over = false;
    while holder.turn().map_err(Failure::NotServed)? == Going::On {
        #[cfg(unix)]
        if is_told(plan::IS_HANDED_OVER) && !was_handed_over {
            was_handed_over = true;
            holder.say_farewell_to_the_other_devices();
        }
    }
    holder.end(0);
    Ok(())
}

pub fn main() -> ExitCode {
    match act() {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            writeln!(io::stderr(), "{failure}").unwrap_or_else(drop);
            ExitCode::FAILURE
        }
    }
}
