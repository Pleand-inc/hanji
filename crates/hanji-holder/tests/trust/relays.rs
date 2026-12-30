#![cfg(test)]

use std::time::Duration;

use hanji_protocol::trust::{AnswerToAnAct, ChangeOfTheComputer, FromApp, StandingOfARelay};
use hanji_trust::{Act, GroupKind, Narrowing};

use crate::app::App;
use crate::certificates::certificates_in;
use crate::device::{Device, approve, remove};
use crate::relay_of_a_test::Guest;
use crate::visited::{InAnOrganization, Visited};
use crate::world::{World, seconds};

pub const LONG_ENOUGH_FOR_AN_ATTEMPT: Duration = Duration::from_secs(3);
pub const LESS_THAN_THE_WAIT_THAT_IS_LEFT: Duration = Duration::from_secs(10);
const LONGEST_WAIT_BEFORE_AN_ATTEMPT: Duration = Duration::from_mins(1);
const SOON_AFTER_AN_ATTEMPT: Duration = Duration::from_secs(12);
const FAILURES_UNTIL_THE_LONGEST_WAIT: usize = 7;

pub fn waits_for_the_relay(app: &mut App, standing: &StandingOfARelay) {
    app.waits_for(&format!("{standing:?}"), |told| {
        told.relays.get(&true) == Some(standing)
    });
}

#[test]
fn a_computer_connects_after_its_person_opened_it_and_leaves_after_it_was_closed() {
    let world = World::named("opened");
    let mut app = world.app();
    let person = app.sets_up();
    let group = app.founds(&person, GroupKind::Personal);
    assert!(world.relay.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
    app.turns_it_on(&person);
    let mut relay = world.relay.takes(group, person.id());
    waits_for_the_relay(&mut app, &StandingOfARelay::Connected);
    let turns_off = Act::Narrow(Narrowing::TurnOff);
    assert_eq!(app.does(&turns_off), AnswerToAnAct::Accepted);
    assert!(relay.is_gone());
    waits_for_the_relay(&mut app, &StandingOfARelay::NotWanted);
}

#[test]
fn a_relay_that_does_not_know_the_group_gets_its_record() {
    let world = World::named("brings");
    let mut app = world.app();
    let person = app.sets_up();
    let group = app.founds(&person, GroupKind::Personal);
    app.turns_it_on(&person);
    let mut relay = world.relay.next_guest();
    relay.proves_itself(group, person.id());
    relay.asks_for_the_statements();
    let brought = relay.brought_everything();
    let record = app.record(GroupKind::Personal).unwrap();
    assert_eq!(brought, record.to_give());
}

#[test]
fn statements_that_the_relay_brings_and_that_a_person_makes_pass_on() {
    let laptop = Device::named("집 맥북", 111);
    let another = Device::named("새 맥", 112);
    let mut visited = Visited::by_the_personal_group_of("passes-on", &[&laptop]);
    let approval = (approve(another.card()), seconds());
    let brought = laptop.states_elsewhere(visited.group, approval);
    visited.relay.gives(std::slice::from_ref(&brought));
    visited
        .app
        .waits_for_the_record(GroupKind::Personal, |record| {
            record.card_of(another.id()).is_some()
        });
    let made = Device::named("셋째 맥", 113);
    let approval = (visited.group, approve(made.card()));
    assert_eq!(
        visited.app.states(&visited.person, approval),
        AnswerToAnAct::Accepted
    );
    let given = visited.relay.statements_until(|statement| {
        statement.signer() == visited.person.id() && *statement.body() == approve(made.card())
    });
    assert!(!given.contains(&brought));
}

#[test]
fn a_refusal_of_the_relay_is_told_and_the_computer_tries_again() {
    let mut world = World::named("not-admitted");
    let mut app = world.app();
    let person = app.sets_up();
    let group = app.founds(&person, GroupKind::Personal);
    app.turns_it_on(&person);
    world.relay.next_guest().closes_with("group not admitted");
    waits_for_the_relay(
        &mut app,
        &StandingOfARelay::Refused("group not admitted".to_owned()),
    );
    world.time_passes(LONGEST_WAIT_BEFORE_AN_ATTEMPT);
    let relay = world.relay.takes(group, person.id());
    waits_for_the_relay(&mut app, &StandingOfARelay::Connected);
    drop(relay);
}

#[test]
fn a_computer_that_another_holder_replaced_makes_no_attempt_until_it_is_opened_anew() {
    let mut visited = Visited::by_the_personal_group_of("replaced", &[]);
    visited.relay.closes_with("replaced");
    waits_for_the_relay(&mut visited.app, &StandingOfARelay::Replaced);
    visited.world.time_passes(LONGEST_WAIT_BEFORE_AN_ATTEMPT);
    let relay = &visited.world.relay;
    assert!(relay.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
    let turns_off = Act::Narrow(Narrowing::TurnOff);
    assert_eq!(visited.app.does(&turns_off), AnswerToAnAct::Accepted);
    visited.app.turns_it_on(&visited.person);
    relay.next_guest();
}

#[test]
fn a_relay_whose_certificate_is_not_trusted_gets_no_proof() {
    let mut world = World::planned("not-trusted");
    let another = certificates_in(&world.base.join("another-authority"));
    world.plan.authority_of_the_relay = another.authority;
    world.start();
    let mut app = world.app();
    let person = app.sets_up();
    app.founds(&person, GroupKind::Personal);
    app.turns_it_on(&person);
    waits_for_the_relay(&mut app, &StandingOfARelay::NotVerified);
    assert!(world.relay.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
}

#[test]
fn a_computer_that_was_removed_makes_no_further_attempt_for_that_group() {
    let mut joined = InAnOrganization::with("removed-itself", &[]);
    joined.app.turns_it_on(&joined.person);
    let group = joined.record.group();
    let mut relay = joined.world.relay.takes(group, joined.person.id());
    let removal = (remove(joined.person.id()), seconds());
    relay.gives(&[joined.administrator.states_elsewhere(group, removal)]);
    assert!(relay.is_gone());
    joined.world.time_passes(LONGEST_WAIT_BEFORE_AN_ATTEMPT);
    let relay = &joined.world.relay;
    assert!(relay.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
    joined
        .app
        .waits_for_the_record(GroupKind::Organization, |record| {
            record.removal_of(joined.person.id()).is_some()
        });
}

#[test]
fn a_computer_that_removed_itself_tries_until_the_relay_has_the_removal() {
    let mut joined = InAnOrganization::with("leaves", &[]);
    joined.app.turns_it_on(&joined.person);
    let (group, own) = (joined.record.group(), joined.person.id());
    refuses(&mut joined.world.relay.takes(group, own));
    let removal = (group, remove(own));
    let answer = joined.app.states(&joined.person, removal);
    assert_eq!(answer, AnswerToAnAct::Accepted);
    refuses(&mut joined.world.relay.next_guest());
    joined.world.time_passes(Duration::from_mins(10));
    let mut relay = joined.world.relay.takes(group, own);
    relay.statements_until(|statement| *statement.body() == remove(own));
    relay.answers_the_next_ping();
    assert!(relay.is_gone());
    joined.world.time_passes(LONGEST_WAIT_BEFORE_AN_ATTEMPT);
    let relay = &joined.world.relay;
    assert!(relay.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
}

#[test]
fn a_press_of_the_person_connects_a_computer_that_was_replaced() {
    let mut visited = Visited::by_the_personal_group_of("pressed", &[]);
    visited.relay.closes_with("replaced");
    waits_for_the_relay(&mut visited.app, &StandingOfARelay::Replaced);
    visited.app.sends(&FromApp::ConnectAgain);
    visited.world.relay.next_guest();
}

fn refuses(guest: &mut Guest) {
    guest.closes_with("too many attempts");
    assert!(guest.is_gone());
}

pub fn computer_that_waits_for_its_next_attempt(name: &str) -> (World, App) {
    let Visited {
        mut world,
        app,
        mut relay,
        ..
    } = Visited::by_the_personal_group_of(name, &[]);
    refuses(&mut relay);
    for _ in 0..FAILURES_UNTIL_THE_LONGEST_WAIT {
        world.time_passes(LONGEST_WAIT_BEFORE_AN_ATTEMPT);
        refuses(&mut world.relay.next_guest());
    }
    world.time_passes(SOON_AFTER_AN_ATTEMPT);
    assert!(world.relay.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
    (world, app)
}

#[test]
fn a_change_of_the_network_starts_an_attempt_while_the_computer_waits() {
    let (world, mut app) = computer_that_waits_for_its_next_attempt("another-network");
    let change = ChangeOfTheComputer::TheNetworkChanged;
    app.sends(&FromApp::ChangeOfTheComputer(change));
    assert!(
        !world
            .relay
            .has_no_guest_within(LESS_THAN_THE_WAIT_THAT_IS_LEFT)
    );
}

#[test]
fn a_change_of_the_network_starts_an_attempt_while_no_app_is_open() {
    let (world, app) = computer_that_waits_for_its_next_attempt("another-network-without-an-app");
    drop(app);
    world.the_network_changes();
    assert!(
        !world
            .relay
            .has_no_guest_within(LESS_THAN_THE_WAIT_THAT_IS_LEFT)
    );
}

#[test]
fn a_computer_that_woke_connects_anew() {
    let mut visited = Visited::by_the_personal_group_of("woke", &[]);
    let change = ChangeOfTheComputer::ItWoke;
    visited.app.sends(&FromApp::ChangeOfTheComputer(change));
    assert!(visited.relay.is_gone());
    visited.world.relay.next_guest();
}
