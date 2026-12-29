#![cfg(test)]

use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use hanji_holder::trusting::OwnKeys;
use hanji_protocol::trust::{FromApp, Pairing, PairingResult};
use hanji_trust::{Keys, SigningKey};

use crate::device::{Device, public_part, signing_key};
use crate::visit::first_message;
use crate::visited::Visited;
use crate::world::World;

const KIND_OF_THE_DEVICE_KEY: u8 = 1;
const KIND_OF_THE_APPROVAL_KEY: u8 = 2;
const MOST_KEYS_OF_A_TEST: u8 = 20;
const LONG_ENOUGH_TO_TELL_EVERYTHING: Duration = Duration::from_secs(1);

struct InTheEnclave {
    wrapped: Vec<u8>,
    private: Vec<u8>,
}

fn key_in_the_enclave(kind: u8, public: &SigningKey) -> InTheEnclave {
    let number = (1..=MOST_KEYS_OF_A_TEST)
        .find(|number| public_part(&signing_key(*number, kind)) == *public)
        .unwrap();
    InTheEnclave {
        wrapped: vec![kind, number],
        private: signing_key(number, kind).to_bytes().to_vec(),
    }
}

fn both_in_the_enclave(keys: &Keys) -> [InTheEnclave; 2] {
    [
        key_in_the_enclave(KIND_OF_THE_DEVICE_KEY, keys.device()),
        key_in_the_enclave(KIND_OF_THE_APPROVAL_KEY, keys.approval()),
    ]
}

pub fn holds(bytes: &[u8], searched: &[u8]) -> bool {
    bytes
        .windows(searched.len())
        .any(|window| window == searched)
}

pub fn content_of_the_files_in(folder: &Path) -> Vec<Vec<u8>> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap())
        .flat_map(|entry| {
            let kind = entry.file_type().unwrap();
            if kind.is_dir() {
                content_of_the_files_in(&entry.path())
            } else if kind.is_file() {
                vec![fs::read(entry.path()).unwrap_or_default()]
            } else {
                Vec::new()
            }
        })
        .collect()
}

fn connected_to(world: &World, name: &str) -> UnixStream {
    let stream = UnixStream::connect(world.socket(name)).unwrap();
    if let Err(cause) = stream.set_read_timeout(Some(LONG_ENOUGH_TO_TELL_EVERYTHING)) {
        assert_eq!(cause.kind(), ErrorKind::InvalidInput, "{cause}");
    }
    stream
}

fn everything_told_over(mut stream: UnixStream) -> Vec<u8> {
    let mut told = Vec::new();
    let mut bytes = vec![0; 65_536];
    loop {
        match stream.read(&mut bytes) {
            Ok(0) => return told,
            Ok(count) => told.extend(&bytes[..count]),
            Err(cause) if cause.kind() == ErrorKind::WouldBlock => return told,
            Err(cause) => panic!("a socket was not read: {cause}"),
        }
    }
}

fn given_out_by_the_commands(world: &World) -> Vec<Vec<u8>> {
    let folder = world.plan.folder.to_str().unwrap();
    [
        &["--version"][..],
        &["--folder", folder],
        &["report", "--folder", folder],
        &["tell", "--folder", folder],
        &["--trial"],
        &["--take-over", "--folder", folder],
        &["start"],
        &["start-command"],
    ]
    .into_iter()
    .map(|words| {
        let output = Command::new(env!("CARGO_BIN_EXE_hanji-holder"))
            .args(words)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        [output.stdout, output.stderr].concat()
    })
    .collect()
}

#[test]
fn the_files_of_hanji_hold_the_signing_keys_only_as_the_enclave_wrapped_them() {
    let world = World::named("wrapped");
    world.app().sets_up();
    let own = OwnKeys::read_at(&world.file_of_the_trust("keys"))
        .unwrap()
        .unwrap();
    assert_ne!(own.public.device(), own.public.approval());
    let [device, approval] = both_in_the_enclave(&own.public);
    assert_eq!(own.wrapped_device_key, device.wrapped);
    assert_eq!(own.wrapped_approval_key, approval.wrapped);
    let files = [&world.plan.folder, world.plan.log.parent().unwrap()]
        .into_iter()
        .flat_map(content_of_the_files_in)
        .collect::<Vec<_>>();
    assert!(files.iter().any(|file| holds(file, own.secret.bytes())));
    for key in [device, approval] {
        assert!(!files.iter().any(|file| holds(file, &key.private)));
    }
}

#[test]
fn the_channel_key_differs_from_the_two_signing_keys() {
    let world = World::named("channel-key");
    world.app().sets_up();
    let own = OwnKeys::read_at(&world.file_of_the_trust("keys"))
        .unwrap()
        .unwrap();
    for key in both_in_the_enclave(&own.public) {
        assert_ne!(own.secret.bytes().as_slice(), key.private);
    }
    for key in [own.public.device(), own.public.approval()] {
        assert!(!holds(key.bytes(), own.public.channel().bytes()));
    }
}

#[test]
fn nothing_that_hanji_gives_out_during_a_pairing_and_a_session_holds_a_private_part() {
    let laptop = Device::named("집 맥북", 171);
    let mut visited = Visited::by_the_personal_group_of("given-out", &[&laptop]);
    let told_to_an_app = connected_to(&visited.world, "trust.sock");
    let mut told_to_a_viewer = connected_to(&visited.world, "holder.sock");
    told_to_a_viewer.write_all(&first_message()).unwrap();
    visited.app.sends(&FromApp::Pairing(Pairing::Started));
    let mut visit = visited.is_asked_by(&laptop).opened();
    visit.is_greeted(&mut visited.relay);
    visited.app.sends(&FromApp::Pairing(Pairing::Ended {
        device: None,
        result: PairingResult::Cancelled,
    }));
    visited
        .world
        .waits_for_the_access_log("the end of the pairing", |line| {
            line.event == "pairing-ended"
        });
    let mut given_out = given_out_by_the_commands(&visited.world);
    given_out.extend(content_of_the_files_in(
        visited.world.plan.log.parent().unwrap(),
    ));
    let sockets = [told_to_an_app, told_to_a_viewer].map(everything_told_over);
    assert!(sockets.iter().all(|told| !told.is_empty()));
    given_out.extend(sockets);
    given_out.push(visit.data);
    for key in both_in_the_enclave(visited.person.card.keys()) {
        assert!(!given_out.iter().any(|given| holds(given, &key.private)));
    }
}
