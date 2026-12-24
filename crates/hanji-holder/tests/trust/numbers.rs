#![cfg(test)]

use std::collections::BTreeSet;
use std::time::Duration;

use hanji_protocol::trust::{ActRefusal, AnswerToAnAct};
use hanji_trust::{Act, ActNumber, Narrowing, Widening};

use crate::device::Device;
use crate::trusted::trusted_by_the_holder_of;
use crate::visited::InAnOrganisation;
use crate::world::World;

const NUMBER_NOT_VALID: AnswerToAnAct = AnswerToAnAct::Refused(ActRefusal::NumberNotValid);
const NUMBERS_OF_A_HOLDER: usize = 5_000;

#[test]
fn an_act_that_comes_over_another_connection_is_refused_and_changes_nothing() {
    let world = World::named("another-connection");
    let person = world.app().sets_up();
    let before = trusted_by_the_holder_of(&world);
    for is_closed in [false, true] {
        let mut giver = world.app();
        let turns_on = person.widens(Widening::TurnOn, giver.number());
        let giver = (!is_closed).then_some(giver);
        assert_eq!(world.app().does(&turns_on), NUMBER_NOT_VALID);
        drop(giver);
    }
    assert_eq!(trusted_by_the_holder_of(&world), before);
}

#[test]
fn of_two_numbers_of_a_connection_the_second_alone_holds() {
    let world = World::named("second-number");
    let mut app = world.app();
    let person = app.sets_up();
    let (first, second) = (app.number(), app.number());
    let turns_on = |number| person.widens(Widening::TurnOn, number);
    assert_eq!(app.does(&turns_on(first)), NUMBER_NOT_VALID);
    assert_eq!(app.does(&turns_on(second)), AnswerToAnAct::Accepted);
}

#[test]
fn an_act_that_let_a_device_in_does_not_let_it_in_again_after_it_was_taken_off() {
    let jisu = Device::named("지수의 맥", 160);
    let mut joined = InAnOrganisation::with("let-in-again", &[&jisu]);
    let number = joined.app.number();
    let lets_in = joined.person.widens(Widening::LetIn(jisu.id()), number);
    let takes_off = Act::Narrow(Narrowing::TakeOff(jisu.id()));
    for act in [&lets_in, &takes_off] {
        assert_eq!(joined.app.does(act), AnswerToAnAct::Accepted);
    }
    assert_eq!(joined.app.does(&lets_in), NUMBER_NOT_VALID);
    let trusted = trusted_by_the_holder_of(&joined.world);
    assert_eq!(trusted.let_in, Some(Vec::new()));
}

#[test]
fn an_act_for_a_number_of_61_seconds_before_is_refused_and_changes_nothing() {
    let mut world = World::named("late");
    let mut app = world.app();
    let person = app.sets_up();
    let before = trusted_by_the_holder_of(&world);
    let turns_on = person.widens(Widening::TurnOn, app.number());
    world.time_passes(Duration::from_secs(61));
    assert_eq!(app.does(&turns_on), NUMBER_NOT_VALID);
    assert_eq!(trusted_by_the_holder_of(&world), before);
}

#[test]
fn a_number_of_no_holder_and_one_of_the_holder_before_are_refused() {
    let mut world = World::named("other-holders");
    let mut app = world.app();
    let person = app.sets_up();
    let of_the_holder_before = app.number();
    world.start_again();
    let mut app = world.app();
    app.person_of_the_computer();
    for number in [ActNumber::from_bytes([5; 16]), of_the_holder_before] {
        let turns_on = person.widens(Widening::TurnOn, number);
        assert_eq!(app.does(&turns_on), NUMBER_NOT_VALID);
    }
}

#[test]
fn no_two_of_10_000_numbers_of_two_holders_are_the_same() {
    let mut world = World::named("many-numbers");
    let mut numbers = BTreeSet::new();
    for _ in 0..2 {
        let mut app = world.app();
        for _ in 0..NUMBERS_OF_A_HOLDER {
            numbers.insert(*app.number().bytes());
        }
        world.start_again();
    }
    assert_eq!(numbers.len(), 2 * NUMBERS_OF_A_HOLDER);
}
