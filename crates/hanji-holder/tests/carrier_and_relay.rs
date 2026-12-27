#![cfg(test)]
#![cfg(unix)]

use std::collections::VecDeque;
use std::env;
use std::fs::{self, File};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant};

use hanji_channel::{Envelope, MOST_BYTES_OF_AN_ENVELOPE};
use hanji_holder::carrier::{
    Carrier, FromTheRelay, Happened, Place, Relay, answer_to_a_challenge,
    every_statement_was_given, now,
};
use hanji_trust::{
    ActNumber, Approval, BYTES_OF_AN_IDENTITY, Body, Card, ChannelKey, Connection, ConnectionKind,
    DeviceId, Draft, Founding, GroupId, GroupKind, Keys, Signature, SigningKey, Statement,
    bytes_of_statements, text_of_a_challenge,
};
use p256::ecdsa::signature::Signer;
use rustix::process::{Pid, Signal, kill_process};
use rustls::ClientConfig;
use rustls::crypto::aws_lc_rs::default_provider;
use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;
use rustls_platform_verifier::verifier_for_dbg;

const FOLDER_OF_THE_RELAY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../relay");
const LONGEST_WAIT: Duration = Duration::from_secs(180);
const PAUSE: Duration = Duration::from_millis(5);
const START: u64 = 1_700_000_000;
const BYTES_BEFORE_THE_CONTENT: usize = 2 + BYTES_OF_AN_IDENTITY;
const LINE_FOR_A_CERTIFICATE: &str = "req -x509 -newkey rsa:2048 -nodes -sha256 -days 30 -subj /CN=localhost -addext subjectAltName=DNS:localhost -addext extendedKeyUsage=serverAuth -keyout key.pem -out certificate.pem";
const LINE_FOR_THE_RELAY: &str = "dev --local --config wrangler.jsonc --persist-to state --ip 127.0.0.1 --inspector-port 0 --local-protocol https --https-key-path key.pem --https-cert-path certificate.pem --show-interactive-dev-session false";
const KEEPS_WRANGLER_OFF_THE_NETWORK: [(&str, &str); 4] = [
    ("CLOUDFLARE_CF_FETCH_ENABLED", "false"),
    ("WRANGLER_HIDE_BANNER", "true"),
    ("WRANGLER_SEND_ERROR_REPORTS", "false"),
    ("WRANGLER_SEND_METRICS", "false"),
];

struct Device {
    card: Card,
    key: p256::ecdsa::SigningKey,
    approval: p256::ecdsa::SigningKey,
}

fn signing_key(number: u8) -> p256::ecdsa::SigningKey {
    p256::ecdsa::SigningKey::from_slice(&[number; 32]).unwrap()
}

fn public_part(key: &p256::ecdsa::SigningKey) -> SigningKey {
    let point = key.verifying_key().to_sec1_point(false);
    SigningKey::from_bytes(point.as_bytes().try_into().unwrap()).unwrap()
}

fn sign(key: &p256::ecdsa::SigningKey, text: &[u8]) -> Signature {
    let signature: p256::ecdsa::Signature = key.sign(text);
    Signature::from_bytes(signature.to_bytes().into())
}

impl Device {
    fn named(name: &str, number: u8) -> Self {
        let (key, approval) = (signing_key(number), signing_key(number + 100));
        let keys = Keys::new(
            public_part(&key),
            public_part(&approval),
            ChannelKey::from_bytes([number; 32]),
        )
        .unwrap();
        Self {
            card: Card::new(keys, name.to_owned()).unwrap(),
            key,
            approval,
        }
    }

    fn states(&self, group: GroupId, body: Body) -> Statement {
        let draft = Draft {
            group,
            signer: self.card.identity(),
            signed_at: START,
            number: ActNumber::from_bytes([1; 16]),
            body,
        };
        let signature = sign(&self.approval, &draft.text().unwrap());
        draft.signed_with(&signature).unwrap()
    }

    fn founds(&self) -> Statement {
        let founding = Founding {
            kind: GroupKind::Personal,
            name: String::new(),
            founder: self.card.clone(),
        };
        self.states(GroupId::from_bytes([0; 32]), Body::Found(founding))
    }

    fn approves(&self, (group, other): (GroupId, &Self)) -> Statement {
        let approval = Approval {
            card: other.card.clone(),
            administrator: false,
        };
        self.states(group, Body::Approve(approval))
    }
}

struct RealRelay {
    folder: PathBuf,
    port: u16,
    program: Child,
}

fn new_folder() -> PathBuf {
    let number = getrandom::u64().unwrap();
    let folder = env::temp_dir().join(format!("hanji-relay-{number:016x}"));
    fs::create_dir(&folder).unwrap();
    folder
}

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port()
}

fn write_the_certificate(folder: &Path) {
    let output = Command::new("/usr/bin/openssl")
        .args(LINE_FOR_A_CERTIFICATE.split(' '))
        .current_dir(folder)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

fn configuration_that_lists(group: GroupId) -> String {
    let digits = group
        .bytes()
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0xF])
        .filter_map(|digit| char::from_digit(digit.into(), 16))
        .collect::<String>();
    let mut text =
        fs::read_to_string(Path::new(FOLDER_OF_THE_RELAY).join("wrangler.jsonc")).unwrap();
    for (written, wanted) in [
        (
            "\"src/worker.ts\"",
            format!("{:?}", format!("{FOLDER_OF_THE_RELAY}/src/worker.ts")),
        ),
        (
            "\"LISTED_GROUPS\": []",
            format!("\"LISTED_GROUPS\": [\"{digits}\"]"),
        ),
    ] {
        assert!(text.contains(written), "the relay configures no {written}");
        text = text.replace(written, &wanted);
    }
    text
}

fn started_in(folder: &Path, port: u16) -> Child {
    let log = File::create(folder.join("log")).unwrap();
    Command::new(Path::new(FOLDER_OF_THE_RELAY).join("node_modules/.bin/wrangler"))
        .args(LINE_FOR_THE_RELAY.split(' '))
        .args(["--port", &port.to_string()])
        .current_dir(folder)
        .envs(KEEPS_WRANGLER_OFF_THE_NETWORK)
        .env("HOME", folder)
        .env("TMPDIR", folder)
        .stdout(log.try_clone().unwrap())
        .stderr(log)
        .spawn()
        .expect("the packages of the relay are installed with `pnpm install`")
}

impl RealRelay {
    fn that_lists(group: GroupId) -> Self {
        let folder = new_folder();
        write_the_certificate(&folder);
        fs::write(
            folder.join("wrangler.jsonc"),
            configuration_that_lists(group),
        )
        .unwrap();
        let port = free_port();
        Self {
            program: started_in(&folder, port),
            folder,
            port,
        }
    }

    fn trust(&self) -> ClientConfig {
        let authority = CertificateDer::from_pem_file(self.folder.join("certificate.pem")).unwrap();
        ClientConfig::builder_with_provider(default_provider().into())
            .with_safe_default_protocol_versions()
            .unwrap()
            .dangerous()
            .with_custom_certificate_verifier(verifier_for_dbg(
                authority,
                default_provider().into(),
            ))
            .with_no_client_auth()
    }

    fn log(&self) -> String {
        fs::read_to_string(self.folder.join("log")).unwrap_or_default()
    }

    fn stop(&mut self) {
        kill_process(Pid::from_child(&self.program), Signal::TERM).unwrap_or_default();
        self.program.wait().unwrap();
    }

    fn start_again(&mut self) {
        self.program = started_in(&self.folder, self.port);
    }
}

impl Drop for RealRelay {
    fn drop(&mut self) {
        if thread::panicking() {
            eprintln!("{}", self.log());
        }
        self.stop();
        fs::remove_dir_all(&self.folder).unwrap_or_default();
    }
}

struct Member {
    device: Device,
    connection: Connection,
    carrier: Carrier,
    came: VecDeque<Happened>,
}

impl Member {
    fn of(relay: &RealRelay, (device, group, kind): (Device, GroupId, ConnectionKind)) -> Self {
        let connection = Connection {
            group,
            device: device.card.identity(),
            kind,
        };
        let mut carrier = Carrier::at_rest(
            Relay::at("localhost", relay.port).unwrap(),
            Place::Group(connection),
            relay.trust(),
        );
        Self {
            came: carrier.connect(now()).into(),
            device,
            connection,
            carrier,
        }
    }

    fn next(&mut self) -> Happened {
        let last = Instant::now() + LONGEST_WAIT;
        loop {
            if let Some(happened) = self.came.pop_front() {
                return happened;
            }
            assert!(Instant::now() < last, "nothing came from the relay");
            thread::sleep(PAUSE);
            self.came.extend(self.carrier.turn(now()));
        }
    }

    fn waits_until_it_is_connected(&mut self) {
        let last = Instant::now() + LONGEST_WAIT;
        loop {
            match self.next() {
                Happened::Connected => return,
                Happened::AttemptBegan | Happened::Cut { .. } => {
                    assert!(Instant::now() < last, "the relay took no connection");
                }
                other @ (Happened::Came(_) | Happened::Said(_)) => panic!("{other:?}"),
            }
        }
    }

    fn next_frame(&mut self) -> Vec<u8> {
        match self.next() {
            Happened::Came(frame) => frame,
            other @ (Happened::AttemptBegan
            | Happened::Connected
            | Happened::Said(_)
            | Happened::Cut { .. }) => panic!("{other:?} in place of a frame"),
        }
    }

    fn proves_itself(&mut self) -> FromTheRelay {
        let FromTheRelay::Challenge(challenge) = FromTheRelay::read(&self.next_frame()).unwrap()
        else {
            panic!("the relay asked nothing");
        };
        let text = text_of_a_challenge(&challenge, &self.connection);
        let signature = sign(&self.device.key, &text);
        let answer = answer_to_a_challenge(self.device.card.keys(), &signature);
        self.carrier.send(answer).unwrap();
        FromTheRelay::read(&self.next_frame()).unwrap()
    }

    fn brings(&mut self, statements: &[Statement]) {
        let bytes = bytes_of_statements(statements);
        self.carrier
            .send(Envelope::Statements(bytes).to_bytes())
            .unwrap();
        self.carrier.send(every_statement_was_given()).unwrap();
    }

    fn takes_the_statements_of_the_relay(&mut self) {
        loop {
            match Envelope::read(&self.next_frame()).unwrap() {
                Envelope::Statements(bytes) if bytes.is_empty() => return,
                Envelope::Statements(_) => {}
                other @ (Envelope::ToAMember(..)
                | Envelope::FromAMember(..)
                | Envelope::NotConnected(_)
                | Envelope::Ping(_)) => panic!("{other:?} in place of the statements"),
            }
        }
    }

    fn enters(&mut self, statements: &[Statement]) {
        self.waits_until_it_is_connected();
        let answer = self.proves_itself();
        self.brings(statements);
        if answer == FromTheRelay::BringTheStatements {
            let taken = FromTheRelay::read(&self.next_frame()).unwrap();
            assert_eq!(taken, FromTheRelay::Taken);
        } else {
            assert_eq!(answer, FromTheRelay::Taken);
        }
        self.takes_the_statements_of_the_relay();
    }

    fn id(&self) -> DeviceId {
        self.connection.device
    }

    fn passes(&mut self, (other, content): (&mut Self, &[u8])) {
        let sent = Envelope::ToAMember(other.id(), content.to_vec());
        self.carrier.send(sent.to_bytes()).unwrap();
        while self.carrier.waits_for_room() {
            self.came.extend(self.carrier.turn(now()));
            thread::sleep(PAUSE);
        }
        let came = Envelope::read(&other.next_frame()).unwrap();
        assert_eq!(came, Envelope::FromAMember(self.id(), content.to_vec()));
    }
}

struct World {
    holder: Member,
    viewer: Member,
    statements: Vec<Statement>,
    relay: RealRelay,
}

impl World {
    fn new() -> Self {
        let (home, office) = (Device::named("집 맥북", 1), Device::named("회사 맥", 2));
        let founding = home.founds();
        let group = founding.group();
        let approval = home.approves((group, &office));
        let relay = RealRelay::that_lists(group);
        Self {
            holder: Member::of(&relay, (home, group, ConnectionKind::Holder)),
            viewer: Member::of(&relay, (office, group, ConnectionKind::Viewer)),
            statements: vec![founding, approval],
            relay,
        }
    }

    fn both_enter(&mut self) {
        self.holder.enters(&self.statements);
        self.viewer.enters(&self.statements);
    }

    fn both_pass(&mut self, content: &[u8]) {
        self.holder.passes((&mut self.viewer, content));
        self.viewer.passes((&mut self.holder, content));
    }
}

#[test]
fn the_carriers_of_two_devices_pass_a_message_both_ways_through_the_real_relay() {
    let mut world = World::new();
    world.both_enter();
    let longest = (0..=255)
        .cycle()
        .take(MOST_BYTES_OF_AN_ENVELOPE - BYTES_BEFORE_THE_CONTENT)
        .collect::<Vec<_>>();
    for content in ["안녕".as_bytes(), &longest] {
        world.both_pass(content);
    }
}

#[test]
fn the_carriers_come_back_by_themselves_when_the_real_relay_starts_again() {
    let mut world = World::new();
    world.both_enter();
    world.relay.stop();
    for member in [&mut world.holder, &mut world.viewer] {
        let happened = member.next();
        assert!(matches!(happened, Happened::Cut { .. }), "{happened:?}");
    }
    world.relay.start_again();
    world.both_enter();
    world.both_pass("다시 왔어".as_bytes());
}
