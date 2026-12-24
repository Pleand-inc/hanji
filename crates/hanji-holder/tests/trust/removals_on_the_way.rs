#![cfg(test)]

use std::thread;
use std::time::{Duration, Instant};

use hanji_channel::AttemptEnd;
use hanji_protocol::trust::{AnswerToAnAct, DeviceIdentity};
use hanji_trust::{GroupKind, Record};

use crate::device::{Device, approve, remove};
use crate::visit::asks;
use crate::visited::Visited;
use crate::world::{World, seconds};

const LONGEST_WAIT: Duration = Duration::from_mins(1);
const TIMES_UNTIL_THE_WAIT_IS_THE_LONGEST: usize = 7;
const TIME_OF_AN_ATTEMPT: Duration = Duration::from_millis(500);
const TIME_BEFORE_THE_RELAY_ANSWERS_AGAIN: Duration = Duration::from_secs(1);

fn holds_the_removal_of(record: &Record, device: &Device) -> bool {
    record.removal_of(device.id()).is_some()
}

fn the_relay_drops_the_next_connection_of(world: &mut World) {
    while world.relay.has_no_guest_within(TIME_OF_AN_ATTEMPT) {
        world.time_passes(LONGEST_WAIT);
    }
}

#[test]
fn a_computer_takes_a_removal_that_the_relay_holds_back_from_the_channel_of_a_member() {
    let (lost, laptop) = (Device::named("잃은 맥", 200), Device::named("집 맥북", 201));
    let mut visited = Visited::by_the_personal_group_of("held-back", &[&lost, &laptop]);
    let mut visit = visited.is_asked_by(&laptop).opened();
    let record = visited.app.record(GroupKind::Personal).unwrap();
    assert!(!holds_the_removal_of(&record, &lost));
    let removal = laptop.states_elsewhere(visited.group, (remove(lost.id()), seconds()));
    visit.channel.give(&[removal]);
    visit.sends(&visited.relay);
    visited
        .app
        .waits_for_the_record(GroupKind::Personal, |record| {
            holds_the_removal_of(record, &lost)
        });
    assert_eq!(
        visited.is_asked_by(&lost).refusal(),
        Some(AttemptEnd::NotAMember)
    );
}

#[test]
fn a_relay_that_answers_again_gets_the_removal_within_60_seconds() {
    let (lost, laptop) = (Device::named("잃은 맥", 202), Device::named("집 맥북", 203));
    let Visited {
        mut world,
        mut app,
        person,
        group,
        relay,
    } = Visited::by_the_personal_group_of("answers-again", &[&lost, &laptop]);
    drop(relay);
    the_relay_drops_the_next_connection_of(&mut world);
    let removal = (group, remove(lost.id()));
    assert_eq!(app.states(&person, removal), AnswerToAnAct::Accepted);
    app.waits_for("a removal that the relay lacks", |told| {
        told.removals
            .as_ref()
            .is_some_and(|open| open.iter().any(|removal| !removal.is_at_the_relay))
    });
    for _ in 0..TIMES_UNTIL_THE_WAIT_IS_THE_LONGEST {
        the_relay_drops_the_next_connection_of(&mut world);
    }
    thread::sleep(TIME_BEFORE_THE_RELAY_ANSWERS_AGAIN);
    let answers_again = Instant::now();
    let mut relay = world.relay.takes(group, person.id());
    relay.statements_until(|statement| *statement.body() == remove(lost.id()));
    assert!(answers_again.elapsed() < LONGEST_WAIT);
}

#[test]
fn a_computer_that_is_removed_too_is_named_no_longer_among_those_that_did_not_tell() {
    let lost = Device::named("잃은 맥", 204);
    let (broken, laptop) = (
        Device::named("고장 난 맥", 205),
        Device::named("집 맥북", 206),
    );
    let mut visited = Visited::by_the_personal_group_of("never-back", &[&lost, &broken, &laptop]);
    let identity = |device: &Device| DeviceIdentity(*device.id().bytes());
    let mut both = vec![identity(&broken), identity(&laptop)];
    both.sort_unstable();
    for (device, untold) in [(&lost, both), (&broken, vec![identity(&laptop)])] {
        let removal = (visited.group, remove(device.id()));
        assert_eq!(
            visited.app.states(&visited.person, removal),
            AnswerToAnAct::Accepted
        );
        visited.app.waits_for("who did not tell", |told| {
            let mut removals = told.removals.iter().flatten();
            let of_the_lost = removals.find(|removal| removal.removed == identity(&lost));
            of_the_lost.is_some_and(|removal| {
                let mut members = removal.members_that_did_not_tell.clone();
                members.sort_unstable();
                members == untold
            })
        });
    }
}

#[test]
fn a_computer_that_is_turned_on_has_the_removal_before_the_removed_device_can_open_it() {
    let (lost, laptop) = (Device::named("잃은 맥", 207), Device::named("집 맥북", 208));
    let world = World::named("closed-during-a-removal");
    let mut app = world.app();
    let person = app.sets_up();
    let group = app.founds(&person, GroupKind::Personal);
    for device in [&lost, &laptop] {
        let approval = (group, approve(device.card()));
        assert_eq!(app.states(&person, approval), AnswerToAnAct::Accepted);
    }
    let removal = laptop.states_elsewhere(group, (remove(lost.id()), seconds()));
    app.turns_it_on(&person);
    let mut relay = world.relay.next_guest();
    relay.proves_itself(group, person.id());
    relay.is_taken_with(&[removal]);
    let refusal = asks(&lost, (group, &person.card), &mut relay).refusal();
    assert_eq!(refusal, Some(AttemptEnd::NotAMember));
    app.waits_for_the_record(GroupKind::Personal, |record| {
        holds_the_removal_of(record, &lost)
    });
}
