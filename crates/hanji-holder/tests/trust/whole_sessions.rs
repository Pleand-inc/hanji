#![cfg(test)]

use std::fs;

use hanji_channel::{AttemptEnd, EndReason, Envelope, Message};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::tabs::Opening;
use hanji_protocol::trust::AnswerToAnAct;
use hanji_trust::{DeviceId, GroupId, GroupKind, statements_in};

use crate::app::App;
use crate::desk::{Desk, OverAChannel, opening};
use crate::device::{Device, Person, remove, signing_key};
use crate::paired::{Paired, pairs};
use crate::visit::asks;
use crate::world::{World, seconds};

const NUMBER_OF_THE_LAPTOP: u8 = 190;
const SENTENCE: &str = "a sentence that nobody else reads";
const TITLE: &str = "제목이 새지 않는다";
const FOLDER: &str = "folder-of-a-secret-plan";
const KIND_OF_A_CHALLENGE: u8 = 6;

struct Office {
    world: World,
    app: App,
    person: Person,
    group: GroupId,
}

fn office(name: &str) -> Office {
    let world = World::named(name);
    let mut app = world.app();
    let person = app.sets_up();
    let group = app.founds(&person, GroupKind::Personal);
    Office {
        world,
        app,
        person,
        group,
    }
}

fn finds(bytes: &[u8], searched: &[u8]) -> bool {
    bytes.windows(searched.len()).any(|part| part == searched)
}

fn works_there(desk: &mut Desk<OverAChannel>, folder: &str) {
    let agent = desk
        .opens(Opening {
            folder: folder.to_owned(),
            ..opening(&format!(
                "printf '\\033]2;{TITLE}\\007'; read line; echo \"$line\" | tr a-z A-Z; exec cat"
            ))
        })
        .agent;
    desk.looks_at(&[agent]);
    desk.types(agent, &format!("{SENTENCE}\n"));
    desk.until_it_shows(agent, &SENTENCE.to_uppercase());
    let is_the_title = |message: &FromHolder| {
        matches!(
            message,
            FromHolder::Terminal(terminal) if terminal.title.as_deref() == Some(TITLE)
        )
    };
    desk.until("the title", |desk| {
        desk.line.visit.messages().iter().any(is_the_title)
    });
}

fn tells_who_talks_to_whom_alone(envelope: &Envelope, (laptop, group): (DeviceId, GroupId)) {
    match envelope {
        Envelope::Statements(content) => assert!(
            content.is_empty()
                || statements_in(content)
                    .iter()
                    .all(|statement| statement.group() == group)
        ),
        Envelope::Ping(content) => assert_eq!(content.len(), 8),
        Envelope::ToAMember(device, content) | Envelope::FromAMember(device, content) => {
            assert_eq!(*device, laptop);
            match Message::read(content).unwrap() {
                Message::Request(request) => {
                    assert_eq!((request.call.asking, request.call.group), (laptop, group));
                }
                Message::Answer(_) | Message::Frame(_) => {}
                other @ (Message::RequestOfAnotherVersion { .. }
                | Message::Refused(..)
                | Message::NotOpen(_)) => panic!("the relay got {other:?}"),
            }
        }
        Envelope::NotConnected(_) => panic!("the relay got its own word"),
    }
}

#[test]
fn a_copy_of_everything_that_the_relay_gets_of_a_session_holds_nothing_of_what_was_done_in_it() {
    let laptop = Device::named("집 맥북", NUMBER_OF_THE_LAPTOP);
    let Office {
        world,
        mut app,
        person,
        group,
    } = office("whole-session");
    let Paired { code, passed, .. } = pairs(&mut app, (&person, group), &laptop);
    app.turns_it_on(&person);
    let mut relay = world.relay.takes(group, person.id());
    let visit = asks(&laptop, (group, &person.card), &mut relay).opened();
    let mut desk = Desk::elsewhere(visit, relay);
    let folder = world.base.join(FOLDER);
    fs::create_dir(&folder).unwrap();
    works_there(&mut desk, folder.to_str().unwrap());

    let over_the_channel = desk.line.relay.copy_of_everything();
    let copy = passed
        .iter()
        .chain(&over_the_channel)
        .map(Vec::as_slice)
        .collect::<Vec<_>>();
    assert!(copy.iter().any(|frame| finds(frame, laptop.id().bytes())));
    let digits = code.replace(' ', "");
    let private_parts = [3, 4].map(|which| signing_key(NUMBER_OF_THE_LAPTOP, which).to_bytes());
    let loud = SENTENCE.to_uppercase();
    let secret = laptop.secret();
    let hidden = [
        SENTENCE.as_bytes(),
        loud.as_bytes(),
        TITLE.as_bytes(),
        FOLDER.as_bytes(),
        &digits.as_bytes()[4..],
        &code.as_bytes()[5..],
        secret.bytes().as_slice(),
        private_parts[0].as_slice(),
        private_parts[1].as_slice(),
    ];
    for searched in hidden {
        assert!(
            !copy.iter().any(|frame| finds(frame, searched)),
            "{searched:?}"
        );
    }
    for frame in &over_the_channel {
        let is_about_the_connection = frame[0] == 0 && frame[1] >= KIND_OF_A_CHALLENGE;
        if !is_about_the_connection {
            let envelope = Envelope::read(frame).unwrap();
            tells_who_talks_to_whom_alone(&envelope, (laptop.id(), group));
        }
    }
}

#[test]
fn two_devices_pair_open_and_remove_each_other_where_no_sign_in_is_configured() {
    for (name, laptop_removes) in [("removes-the-laptop", false), ("removes-the-office", true)] {
        let laptop = Device::named("집 맥북", 191);
        let Office {
            world,
            mut app,
            person,
            group,
        } = office(name);
        let paired = pairs(&mut app, (&person, group), &laptop);
        assert_eq!(
            paired.record.to_bytes(),
            app.record(GroupKind::Personal).unwrap().to_bytes()
        );
        app.turns_it_on(&person);
        let mut relay = world.relay.takes(group, person.id());
        let way = (group, &person.card);
        let mut visit = asks(&laptop, way, &mut relay).opened();
        visit.is_greeted(&mut relay);
        let removed = if laptop_removes {
            let removal = remove(person.id());
            relay.gives(&[laptop.states_elsewhere(group, (removal, seconds()))]);
            assert!(relay.is_gone());
            person.id()
        } else {
            let removal = (group, remove(laptop.id()));
            assert_eq!(app.states(&person, removal), AnswerToAnAct::Accepted);
            assert_eq!(visit.end(&mut relay), EndReason::NotAMember);
            let refusal = asks(&laptop, way, &mut relay).refusal();
            assert_eq!(refusal, Some(AttemptEnd::NotAMember));
            laptop.id()
        };
        app.waits_for_the_record(GroupKind::Personal, |record| {
            record.removal_of(removed).is_some()
        });
    }
}
