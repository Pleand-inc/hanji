#![cfg(test)]

use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use hanji_channel::{AttemptEnd, Code, EndReason};
use hanji_protocol::tabs::Opening;
use hanji_protocol::trust::{AnswerToAnAct, DeviceIdentity, FromApp, Pairing, PairingResult};
use hanji_trust::{Act, Body, GroupId, GroupKind, Narrowing, Widening};

use crate::app::{App, NAME_OF_THE_COMPUTER};
use crate::desk::{Desk, OverAChannel, opening};
use crate::device::{Device, Person, approve, remove, signing_key};
use crate::lines_of_access::{
    LineOfAccess, NO_RECORD_HOLDS_IT, file_of, in_hexadecimal, lines_of, waits_for_a_line,
};
use crate::visit::{asks, first_message};
use crate::visited::Visited;
use crate::world::{PATIENCE, World, seconds};

const NAME: &str = "집 맥북";
const REFUSED: &str = "channel-refused";
const ENDED: &str = "channel-ended";
const HALF_A_MINUTE: Duration = Duration::from_secs(30);
const HALF_MINUTES_OF_THE_CHANNEL: u32 = 20;
const LONG_ENOUGH_TO_ACKNOWLEDGE: Duration = Duration::from_millis(800);
const FILES_OF_THREE_MEBIBYTES: usize = 3;
const BYTES_THAT_TELL_A_FRAME_FROM_OTHERS: usize = 32;

struct Administrator {
    app: App,
    person: Person,
    signed_at: u64,
}

impl Administrator {
    fn states(&mut self, statement: (GroupId, Body)) {
        self.signed_at += 1;
        let number = self.app.number();
        let statement = self.person.states(statement, (self.signed_at, number));
        let answer = self.app.does(&Act::State(Box::new(statement)));
        assert_eq!(answer, AnswerToAnAct::Accepted);
    }

    fn widens(&mut self, widening: Widening) {
        let answer = self.app.widens(&self.person, widening);
        assert_eq!(answer, AnswerToAnAct::Accepted);
    }

    fn narrows(&mut self, narrowing: Narrowing) {
        let answer = self.app.does(&Act::Narrow(narrowing));
        assert_eq!(answer, AnswerToAnAct::Accepted);
    }
}

fn is_used_for_ten_minutes(world: &mut World, desk: &mut Desk<OverAChannel>) {
    for _ in 0..HALF_MINUTES_OF_THE_CHANNEL {
        world.time_passes(HALF_A_MINUTE);
        desk.looks_at(&[]);
        let since = Instant::now();
        while since.elapsed() < LONG_ENOUGH_TO_ACKNOWLEDGE {
            desk.goes_on();
        }
    }
    assert_eq!(desk.line.visit.ended, None);
}

fn is_left(desk: &mut Desk<OverAChannel>) {
    desk.line.visit.channel.end(EndReason::WindowLeft);
    while !desk.line.visit.channel.is_over() {
        desk.goes_on();
    }
}

fn is_of(line: &LineOfAccess, (device, name): (&str, &str)) -> bool {
    line.device.as_deref() == Some(device)
        && line.name.as_deref() == Some(name)
        && line.unknown.is_none()
}

#[test]
fn each_event_of_a_device_that_was_paired_used_and_removed_has_a_line_with_who_and_why() {
    let laptop = Device::named(NAME, 192);
    let mut world = World::named("every-event");
    let mut app = world.app();
    let person = app.sets_up();
    let group = app.founds(&person, GroupKind::Organisation);
    let own = person.id();
    let card = person.card.clone();
    let mut administrator = Administrator {
        app,
        person,
        signed_at: seconds(),
    };
    administrator.app.sends(&FromApp::Pairing(Pairing::Started));
    administrator.states((group, approve(laptop.card())));
    let ended = Pairing::Ended {
        device: Some(DeviceIdentity(*laptop.id().bytes())),
        result: PairingResult::Joined,
    };
    administrator.app.sends(&FromApp::Pairing(ended));
    administrator.widens(Widening::LetIn(laptop.id()));
    administrator.widens(Widening::TurnOn);
    let mut first_relay = world.relay.takes(group, own);
    administrator.narrows(Narrowing::TurnOff);
    assert!(first_relay.is_gone());
    administrator.widens(Widening::TurnOn);

    let mut relay = world.relay.takes(group, own);
    let visit = asks(&laptop, (group, &card), &mut relay).opened();
    let mut desk = Desk::elsewhere(visit, relay);
    is_used_for_ten_minutes(&mut world, &mut desk);
    is_left(&mut desk);
    assert_eq!(waits_for_a_line(&world, ENDED).reason, "window left");
    administrator.states((group, Body::Renew(vec![laptop.id()])));
    administrator.states((group, Body::MakeAdministrator(laptop.id())));
    administrator.narrows(Narrowing::TakeOff(laptop.id()));
    administrator.states((group, remove(laptop.id())));
    let refusal = asks(&laptop, (group, &card), &mut desk.line.relay).refusal();
    assert_eq!(refusal, Some(AttemptEnd::NotAMember));
    world.time_passes(Duration::from_mins(1));
    waits_for_a_line(&world, REFUSED);

    let act = "an act at this computer";
    let of_the_computer = (in_hexadecimal(own.bytes()), NAME_OF_THE_COMPUTER);
    let of_the_laptop = (in_hexadecimal(laptop.id().bytes()), NAME);
    let expected = [
        ("group-founded", &of_the_computer, act),
        ("pairing-started", &of_the_computer, "a person started it"),
        ("device-approved", &of_the_laptop, act),
        ("pairing-ended", &of_the_laptop, "joined"),
        ("let-in", &of_the_laptop, act),
        ("opened-to-other-devices", &of_the_computer, act),
        ("closed-to-other-devices", &of_the_computer, act),
        ("opened-to-other-devices", &of_the_computer, act),
        ("channel-opened", &of_the_laptop, "its keys were proven"),
        (ENDED, &of_the_laptop, "window left"),
        ("place-renewed", &of_the_laptop, act),
        ("administrator-made", &of_the_laptop, act),
        ("taken-off-the-list", &of_the_laptop, act),
        ("device-removed", &of_the_laptop, act),
        (REFUSED, &of_the_laptop, "not a member"),
    ];
    let lines = lines_of(&world);
    let after_the_keys = &lines[1..];
    assert_eq!(lines[0].event, "keys-made");
    assert_eq!(after_the_keys.len(), expected.len(), "{lines:?}");
    for (line, (event, (device, name), reason)) in after_the_keys.iter().zip(expected) {
        assert_eq!((line.event.as_str(), line.reason.as_str()), (event, reason));
        assert!(is_of(line, (device, name)), "{line:?}");
        assert!(line.has_the_time_of_a_clock(), "{line:?}");
        assert_eq!((line.count, line.dropped_before), (1, None));
    }
}

#[test]
fn a_stranger_with_the_name_of_a_member_has_one_line_with_its_identity_and_no_name() {
    let member = Device::named(NAME, 193);
    let with_a_line_break = format!("{NAME}\n{{\"event\":\"let-in\"}}");
    for (world, name) in [
        ("name-of-a-member", NAME),
        ("name-with-a-break", with_a_line_break.as_str()),
    ] {
        let stranger = Device::named(name, 194);
        let mut visited = Visited::by_the_personal_group_of(world, &[&member]);
        assert_eq!(visited.is_asked_by(&stranger).refusal(), None);
        visited.world.time_passes(Duration::from_hours(1));
        let line = waits_for_a_line(&visited.world, REFUSED);
        assert!(line.is_about(stranger.id()));
        assert_eq!(line.name, None);
        assert_eq!(line.unknown.as_deref(), Some(NO_RECORD_HOLDS_IT));
        assert_eq!(line.count, 1);
        let lines = lines_of(&visited.world);
        let about_the_stranger = lines
            .iter()
            .filter(|line| line.is_about(stranger.id()))
            .count();
        assert_eq!(about_the_stranger, 1);
        assert!(lines.iter().all(|line| line.event != "let-in"));
    }
}

fn attaches_and_leaves(world: &World) {
    let mut stream = UnixStream::connect(world.socket("holder.sock")).unwrap();
    stream.set_read_timeout(Some(PATIENCE)).unwrap();
    stream.write_all(&first_message()).unwrap();
    stream.read_exact(&mut [0]).unwrap();
}

#[test]
fn three_mebibytes_in_the_log_of_the_holder_push_no_line_out_of_the_log_of_access() {
    let laptop = Device::named(NAME, 195);
    let visited = Visited::by_the_personal_group_of("log-of-the-holder", &[&laptop]);
    let world = &visited.world;
    let before = waits_for_a_line(world, "device-approved");
    assert!(before.is_about(laptop.id()) && before.name.as_deref() == Some(NAME));
    let mut length = 0;
    let mut full_files = 0;
    let began = Instant::now();
    while full_files < FILES_OF_THREE_MEBIBYTES {
        attaches_and_leaves(world);
        let now = fs::metadata(&world.plan.log).map_or(0, |log| log.len());
        full_files += usize::from(now < length);
        length = now;
        assert!(began.elapsed() < 5 * PATIENCE, "the log was not filled");
    }
    assert!(lines_of(world).contains(&before));
}

fn hidden_from_the_log(laptop: &Device, frames: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let ends_of_the_frames = frames
        .iter()
        .filter_map(|frame| frame.last_chunk::<BYTES_THAT_TELL_A_FRAME_FROM_OTHERS>())
        .map(|end| end.to_vec());
    let keys_of_the_device = [3, 4].map(|which| signing_key(196, which).to_bytes().to_vec());
    ends_of_the_frames
        .chain(keys_of_the_device)
        .chain([laptop.secret().bytes().to_vec()])
        .collect()
}

#[test]
fn the_log_of_access_holds_nothing_of_what_passed_after_failures() {
    let (word, password) = ("a-marked-word", "correct horse battery");
    let laptop = Device::named(NAME, 196);
    let mut visited = Visited::by_the_personal_group_of("after-failures", &[&laptop]);
    let code = Code::draw(4_821).unwrap().shown().as_str().to_owned();
    for pairing in [
        Pairing::Started,
        Pairing::Ended {
            device: None,
            result: PairingResult::CodeDidNotMatch,
        },
    ] {
        visited.app.sends(&FromApp::Pairing(pairing));
    }
    let without_its_key = laptop.with_the_device_key_of(&Device::named("다른 맥", 197));
    assert_eq!(visited.is_asked_by(&without_its_key).refusal(), None);
    let visit = visited.is_asked_by(&laptop).opened();
    let Visited {
        mut world,
        app: _app,
        person,
        relay,
        ..
    } = visited;
    let mut desk = Desk::elsewhere(visit, relay);
    let folder = world.base.join(word);
    fs::create_dir(&folder).unwrap();
    let agent = desk
        .opens(Opening {
            folder: folder.to_str().unwrap().to_owned(),
            ..opening(&format!(
                "printf '\\033]2;{word}\\007'; echo {word}; read line; echo got it; exec cat"
            ))
        })
        .agent;
    desk.looks_at(&[agent]);
    desk.until_it_shows(agent, word);
    desk.types(agent, &format!("{password}\n"));
    desk.until_it_shows(agent, "got it");
    desk.line.visit.sends_a_changed_frame(&desk.line.relay);
    let ended = waits_for_a_line(&world, ENDED);
    assert_eq!(ended.reason, "frame not authentic");
    world.time_passes(Duration::from_mins(1));
    assert_eq!(waits_for_a_line(&world, REFUSED).reason, "keys not proven");

    let log = fs::read(file_of(&world)).unwrap();
    let finds = |searched: &[u8]| log.windows(searched.len()).any(|part| part == searched);
    for text in [word, password, &code, &code.replace(' ', "")] {
        assert!(!finds(text.as_bytes()), "{text}");
        assert!(!finds(in_hexadecimal(text.as_bytes()).as_bytes()), "{text}");
    }
    let frames = desk.line.relay.copy_of_everything();
    for bytes in hidden_from_the_log(&laptop, &frames) {
        assert!(!finds(&bytes) && !finds(in_hexadecimal(&bytes).as_bytes()));
    }
    let known = [person.id(), laptop.id()];
    let reasons = [
        "a person started it",
        "an act at this computer",
        "code did not match",
        "frame not authentic",
        "its keys were proven",
        "keys not proven",
    ];
    for line in &lines_of(&world)[1..] {
        assert!(known.iter().any(|device| line.is_about(*device)));
        assert!(reasons.contains(&line.reason.as_str()), "{line:?}");
        let name = line.name.as_deref();
        assert!([Some(NAME), Some(NAME_OF_THE_COMPUTER)].contains(&name));
    }
}
