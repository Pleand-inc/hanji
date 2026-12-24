#![cfg(test)]

use std::time::Duration;

use hanji_channel::{AttemptEnd, Carried, ChannelNumber, EarlyRefusal, Envelope, Message, VERSION};
use hanji_protocol::trust::AnswerToAnAct;
use hanji_trust::{DeviceId, GroupKind, Widening};

use crate::device::{Device, approve};
use crate::visit::asks;
use crate::visited::{InAnOrganisation, Visited};
use crate::world::PATIENCE;

const SOME_NUMBER: ChannelNumber = ChannelNumber::from_bytes([3; 16]);

#[test]
fn a_member_of_the_personal_group_opens_the_computer_and_a_stranger_gets_no_answer() {
    let laptop = Device::named("집 맥북", 130);
    let mut visited = Visited::by_the_personal_group_of("member", &[&laptop]);
    let stranger = Device::named("낯선 맥", 131);
    assert_eq!(visited.is_asked_by(&stranger).refusal(), None);
    let mut visit = visited.is_asked_by(&laptop).opened();
    visit.is_greeted(&mut visited.relay);
    let record = visited.app.record(GroupKind::Personal).unwrap();
    visit.goes_on_until(
        &mut visited.relay,
        ("the statements of the group", |visit| {
            visit.statements == record.to_give()
        }),
    );
}

#[test]
fn a_device_with_the_keys_of_another_one_opens_nothing() {
    let laptop = Device::named("집 맥북", 132);
    let mut visited = Visited::by_the_personal_group_of("other-keys", &[&laptop]);
    let mut without_the_channel_key = Device::named("집 맥북", 132);
    without_the_channel_key.person.card = laptop.card().clone();
    assert_eq!(
        visited.is_asked_by(&without_the_channel_key).refusal(),
        None
    );
    let without_the_device_key = laptop.with_the_device_key_of(&Device::named("다른 맥", 133));
    assert_eq!(visited.is_asked_by(&without_the_device_key).refusal(), None);
}

#[test]
fn a_device_of_the_organisation_opens_the_computer_after_its_person_let_it_in() {
    let (jisu, another) = (
        Device::named("지수의 맥", 134),
        Device::named("민호의 맥", 135),
    );
    let mut joined = InAnOrganisation::with("let-in", &[&jisu, &another]);
    joined.app.turns_it_on(&joined.person);
    let group = joined.record.group();
    let mut relay = joined.world.relay.takes(group, joined.person.id());
    let way = (group, &joined.person.card);
    let refusal = asks(&jisu, way, &mut relay).refusal();
    assert_eq!(refusal, Some(AttemptEnd::NotLetIn));
    assert_eq!(
        joined
            .app
            .widens(&joined.person, Widening::LetIn(jisu.id())),
        AnswerToAnAct::Accepted
    );
    asks(&jisu, way, &mut relay).opened();
    let refusal = asks(&another, way, &mut relay).refusal();
    assert_eq!(refusal, Some(AttemptEnd::NotLetIn));
}

fn answer_to(visited: &mut Visited, (device, message): (DeviceId, Vec<u8>)) -> Option<Message> {
    let envelope = Envelope::FromAMember(device, message);
    visited.relay.says(&envelope);
    let answer = visited.relay.content_to(device, PATIENCE)?;
    Some(Message::read(&answer).unwrap())
}

#[test]
fn a_request_of_another_version_gets_the_version_of_the_holder() {
    let laptop = Device::named("집 맥북", 136);
    let mut visited = Visited::by_the_personal_group_of("version", &[&laptop]);
    let computer = hanji_channel::Computer {
        group: visited.group,
        own: laptop.id(),
        card: visited.person.card.clone(),
    };
    let now = hanji_holder::carrier::now();
    let (asking, mut request) =
        hanji_channel::Asking::begin(&computer, &laptop.secret(), now).unwrap();
    let place_of_the_version = 1 + 16;
    request[place_of_the_version..place_of_the_version + 2]
        .copy_from_slice(&(VERSION + 1).to_be_bytes());
    assert_eq!(
        answer_to(&mut visited, (laptop.id(), request)),
        Some(Message::Refused(
            asking.call().number,
            EarlyRefusal::VersionNotSupported {
                version_of_the_holder: VERSION
            }
        ))
    );
}

#[test]
fn a_member_learns_that_its_channel_is_not_open_and_a_stranger_does_not() {
    let laptop = Device::named("집 맥북", 137);
    let mut visited = Visited::by_the_personal_group_of("stray", &[&laptop]);
    let stray = Message::Frame(Carried {
        number: SOME_NUMBER,
        content: vec![1; 40],
    });
    let stranger = Device::named("낯선 맥", 138).id();
    visited
        .relay
        .says(&Envelope::FromAMember(stranger, stray.to_bytes()));
    assert_eq!(
        answer_to(&mut visited, (laptop.id(), stray.to_bytes())),
        Some(Message::NotOpen(SOME_NUMBER))
    );
    assert!(
        visited
            .relay
            .content_to(stranger, Duration::from_millis(100))
            .is_none()
    );
}

#[test]
fn a_device_that_joined_after_the_opening_opens_the_computer() {
    let laptop = Device::named("집 맥북", 139);
    let mut visited = Visited::by_the_personal_group_of("later", &[]);
    assert_eq!(visited.is_asked_by(&laptop).refusal(), None);
    let approval = (visited.group, approve(laptop.card()));
    assert_eq!(
        visited.app.states(&visited.person, approval),
        AnswerToAnAct::Accepted
    );
    visited.is_asked_by(&laptop).opened();
}
