#![cfg(test)]

use std::time::Duration;

use hanji_protocol::trust::{ActRefusal, AnswerToAnAct};
use hanji_trust::{Act, ActNumber, GroupKind, Narrowing, Widening};

use crate::device::{Device, GROUP_OF_A_FOUNDING, Person, approve};
use crate::visited::InAnOrganisation;
use crate::world::World;

const NUMBER_NOT_VALID: AnswerToAnAct = AnswerToAnAct::Refused(ActRefusal::NumberNotValid);
const NOT_SIGNED: AnswerToAnAct = AnswerToAnAct::Refused(ActRefusal::NotSigned);

fn signed_by_another_key(person: &Person) -> Person {
    Person {
        approval: Device::named("다른 열쇠", 120).person.approval,
        card: person.card.clone(),
    }
}

#[test]
fn an_act_that_another_key_signed_is_refused_and_leaves_its_number_to_the_genuine_one() {
    let world = World::named("not-signed");
    let mut app = world.app();
    let person = app.sets_up();
    let number = app.number();
    let forged = signed_by_another_key(&person).widens(Widening::TurnOn, number);
    assert_eq!(app.does(&forged), NOT_SIGNED);
    assert_eq!(app.told.is_open, Some(false));
    let genuine = person.widens(Widening::TurnOn, number);
    assert_eq!(app.does(&genuine), AnswerToAnAct::Accepted);
}

#[test]
fn a_signed_act_is_taken_once() {
    let world = World::named("once");
    let mut app = world.app();
    let person = app.sets_up();
    let number = app.number();
    let turns_on = person.widens(Widening::TurnOn, number);
    assert_eq!(app.does(&turns_on), AnswerToAnAct::Accepted);
    let turns_off = Act::Narrow(Narrowing::TurnOff);
    assert_eq!(app.does(&turns_off), AnswerToAnAct::Accepted);
    assert_eq!(app.does(&turns_on), NUMBER_NOT_VALID);
    app.waits_for("a closed computer", |told| told.is_open == Some(false));
}

#[test]
fn a_number_holds_on_its_connection_until_the_next_one_or_for_a_minute() {
    let mut world = World::named("numbers");
    let mut app = world.app();
    let person = app.sets_up();
    let turns_on = |number: ActNumber| person.widens(Widening::TurnOn, number);
    let first = app.number();
    assert_eq!(world.app().does(&turns_on(first)), NUMBER_NOT_VALID);
    let second = app.number();
    assert_eq!(app.does(&turns_on(first)), NUMBER_NOT_VALID);
    world.time_passes(Duration::from_secs(61));
    assert_eq!(app.does(&turns_on(second)), NUMBER_NOT_VALID);
    assert_eq!(
        app.does(&turns_on(ActNumber::from_bytes([5; 16]))),
        NUMBER_NOT_VALID
    );
}

#[test]
fn a_device_of_no_organisation_is_not_let_in() {
    let world = World::named("stranger-to-let-in");
    let mut app = world.app();
    let person = app.sets_up();
    let stranger = Device::named("낯선 맥", 101);
    assert_eq!(
        app.widens(&person, Widening::LetIn(stranger.id())),
        AnswerToAnAct::Refused(ActRefusal::NotAMember)
    );
}

#[test]
fn a_computer_founds_one_personal_group() {
    let world = World::named("second-group");
    let mut app = world.app();
    let person = app.sets_up();
    app.founds(&person, GroupKind::Personal);
    let again = (GROUP_OF_A_FOUNDING, person.founding(GroupKind::Personal));
    assert_eq!(
        app.states(&person, again),
        AnswerToAnAct::Refused(ActRefusal::AlreadyInAGroup)
    );
}

#[test]
fn a_member_that_is_no_administrator_does_not_approve() {
    let mut joined = InAnOrganisation::with("no-administrator", &[]);
    let colleague = Device::named("지수의 맥", 102);
    let approval = (joined.record.group(), approve(colleague.card()));
    assert_eq!(
        joined.app.states(&joined.person, approval),
        AnswerToAnAct::Refused(ActRefusal::NotAllowedToSign)
    );
}

#[test]
fn joining_a_personal_group_closes_an_open_computer() {
    let mut joined = InAnOrganisation::with("joins-personal", &[]);
    joined.app.turns_it_on(&joined.person);
    let laptop = Device::named("집 맥북", 103);
    let mut record = laptop.founds(GroupKind::Personal, crate::world::seconds());
    let approval = (approve(&joined.person.card), crate::world::seconds());
    record.take(vec![laptop.states_elsewhere(record.group(), approval)]);
    let joining = Widening::Join(record.to_bytes());
    assert_eq!(
        joined.app.widens(&joined.person, joining),
        AnswerToAnAct::Accepted
    );
    joined.app.waits_for("a closed computer", |told| {
        told.is_open == Some(false) && told.records.values().all(|record| !record.is_empty())
    });
}
