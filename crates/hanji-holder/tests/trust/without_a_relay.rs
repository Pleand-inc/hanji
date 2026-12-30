#![cfg(test)]

use std::fs;
use std::time::Duration;

use hanji_protocol::trust::{AnswerToAnAct, AnswerToSettingUp, DeviceIdentity, FromApp};
use hanji_trust::{Act, Body, GroupKind, Narrowing, Widening};

use crate::app::App;
use crate::device::{Device, Person, approve, remove};
use crate::relays::LONG_ENOUGH_FOR_AN_ATTEMPT;
use crate::visited::InAnOrganization;
use crate::window::Window;
use crate::world::World;

fn makes_no_attempt(world: &World) {
    for relay in [&world.relay, &world.other_relay] {
        assert!(relay.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
    }
}

fn waits_for_a_removal_that_the_relay_lacks(app: &mut App, removed: &Person) {
    let removed = DeviceIdentity(*removed.id().bytes());
    app.waits_for("a removal that the relay lacks", |told| {
        told.removals.as_ref().is_some_and(|open| {
            open.iter()
                .any(|removal| removal.removed == removed && !removal.is_at_the_relay)
        })
    });
}

#[test]
fn a_holder_that_was_never_told_a_relay_makes_no_attempt_and_its_terminals_work() {
    let mut world = World::without_a_relay("never-told");
    fs::write(world.base.join(".zshrc"), "").unwrap();
    let mut window = Window::attached_to(&world);
    let terminal = window.opens_lines("echo ready; exec cat");
    window.shows(terminal);
    window.until_it_shows(terminal, "ready");
    let mut app = world.app();
    let person = app.sets_up();
    app.founds(&person, GroupKind::Personal);
    app.turns_it_on(&person);
    app.sends(&FromApp::ConnectAgain);
    world.the_network_changes();
    world.time_passes(Duration::from_hours(1));
    makes_no_attempt(&world);
    assert!(!world.text_of_the_log().contains("request-failed"));
}

#[test]
fn groups_and_keys_are_made_kept_and_given_up_without_a_relay() {
    for kind in [GroupKind::Personal, GroupKind::Organization] {
        let mut world = World::without_a_relay(&format!("made-without-{kind:?}"));
        let mut app = world.app();
        let person = app.sets_up();
        let group = app.founds(&person, kind);
        world.start_again();
        let mut app = world.app();
        assert_eq!(app.person_of_the_computer().id(), person.id());
        app.waits_for_the_record(kind, |record| record.group() == group);
        assert_eq!(app.asks_to_set_up(true), AnswerToSettingUp::Done);
        let mut anew = world.app();
        assert_ne!(anew.person_of_the_computer().id(), person.id());
        anew.is_answered();
        assert!(anew.record(kind).is_none());
    }
}

#[test]
fn what_is_taken_away_without_a_relay_is_in_force_and_waits_for_one() {
    let (jisu, laptop) = (
        Device::named("지수의 맥", 220),
        Device::named("집 맥북", 221),
    );
    let mut joined = InAnOrganization::with("taken-away", &[&jisu]);
    let InAnOrganization { app, person, .. } = &mut joined;
    app.names_no_relay();
    let group = app.founds(person, GroupKind::Personal);
    let approval = (group, approve(laptop.card()));
    assert_eq!(app.states(person, approval), AnswerToAnAct::Accepted);
    app.turns_it_on(person);
    let lets_in = Widening::LetIn(jisu.id());
    assert_eq!(app.widens(person, lets_in), AnswerToAnAct::Accepted);
    let removal = (group, remove(laptop.id()));
    assert_eq!(app.states(person, removal), AnswerToAnAct::Accepted);
    for narrowing in [Narrowing::TakeOff(jisu.id()), Narrowing::TurnOff] {
        assert_eq!(app.does(&Act::Narrow(narrowing)), AnswerToAnAct::Accepted);
    }
    waits_for_a_removal_that_the_relay_lacks(app, &laptop.person);
    app.waits_for("a closed computer with nobody on the list", |told| {
        told.is_open == Some(false) && told.let_in.as_ref().is_some_and(Vec::is_empty)
    });
    app.waits_for_the_record(GroupKind::Personal, |record| {
        record.removal_of(laptop.id()).is_some()
    });
    makes_no_attempt(&joined.world);
}

#[test]
fn a_computer_leaves_an_organization_without_a_relay_and_its_removal_waits() {
    let mut joined = InAnOrganization::with("leaves-without-a-relay", &[]);
    joined.app.names_no_relay();
    let own = joined.person.id();
    let removal = (joined.record.group(), remove(own));
    assert_eq!(
        joined.app.states(&joined.person, removal),
        AnswerToAnAct::Accepted
    );
    waits_for_a_removal_that_the_relay_lacks(&mut joined.app, &joined.person);
    joined
        .app
        .waits_for_the_record(GroupKind::Organization, |record| {
            record.removal_of(own).is_some()
        });
    makes_no_attempt(&joined.world);
}

#[test]
fn an_administrator_signs_for_a_member_without_a_relay() {
    let (company, jisu) = (
        Device::named("회사 맥", 222),
        Device::named("지수의 맥", 223),
    );
    let world = World::without_a_relay("signs-without-a-relay");
    let mut app = world.app();
    let person = app.sets_up();
    let group = app.founds(&person, GroupKind::Organization);
    for body in [
        approve(company.card()),
        approve(jisu.card()),
        Body::MakeAdministrator(company.id()),
        Body::Renew(vec![jisu.id()]),
    ] {
        assert_eq!(app.states(&person, (group, body)), AnswerToAnAct::Accepted);
    }
    let lets_in = Widening::LetIn(jisu.id());
    assert_eq!(app.widens(&person, lets_in), AnswerToAnAct::Accepted);
}
