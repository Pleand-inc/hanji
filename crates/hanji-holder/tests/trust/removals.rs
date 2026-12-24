#![cfg(test)]

use hanji_protocol::trust::{AnswerToAnAct, DeviceIdentity, FromApp, StatementsOfAMember};
use hanji_trust::{Act, GroupKind, Narrowing, bytes_of_statements};

use crate::app::Told;
use crate::device::{Device, approve, remove};
use crate::visited::Visited;
use crate::world::{World, seconds};

fn members_that_did_not_tell(told: &Told) -> Option<Vec<DeviceIdentity>> {
    let removals = told.removals.as_ref()?;
    Some(
        removals
            .iter()
            .flat_map(|removal| removal.members_that_did_not_tell.clone())
            .collect(),
    )
}

fn identity(device: &Device) -> DeviceIdentity {
    DeviceIdentity(*device.id().bytes())
}

#[test]
fn a_closed_computer_connects_for_the_removal_alone_and_leaves_when_the_relay_has_it() {
    let (lost, laptop) = (Device::named("잃은 맥", 114), Device::named("집 맥북", 115));
    let world = World::named("removal-while-closed");
    let mut app = world.app();
    let person = app.sets_up();
    let group = app.founds(&person, GroupKind::Personal);
    for device in [&lost, &laptop] {
        let approval = (group, approve(device.card()));
        assert_eq!(app.states(&person, approval), AnswerToAnAct::Accepted);
    }
    let removal = (group, remove(lost.id()));
    assert_eq!(app.states(&person, removal), AnswerToAnAct::Accepted);
    app.waits_for("a removal that the relay lacks", |told| {
        told.removals
            .as_ref()
            .is_some_and(|open| open.iter().any(|removal| !removal.is_at_the_relay))
    });
    let mut relay = world.relay.takes(group, person.id());
    relay.statements_until(|statement| *statement.body() == remove(lost.id()));
    let asked = crate::visit::asks(&laptop, (group, &person.card), &mut relay);
    assert_eq!(asked.refusal(), None);
    relay.answers_the_next_ping();
    assert!(relay.is_gone());
    app.waits_for("a removal that the relay has", |told| {
        told.removals
            .as_ref()
            .is_some_and(|open| open.iter().all(|removal| removal.is_at_the_relay))
    });
    assert_eq!(
        members_that_did_not_tell(&app.told),
        Some(vec![identity(&laptop)])
    );
}

#[test]
fn a_member_that_gives_the_removal_over_its_channel_told_that_it_has_it() {
    let (lost, laptop) = (Device::named("잃은 맥", 116), Device::named("집 맥북", 117));
    let mut visited = Visited::by_the_personal_group_of("told", &[&lost, &laptop]);
    let mut visit = visited.is_asked_by(&laptop).opened();
    let removal = (visited.group, remove(lost.id()));
    assert_eq!(
        visited.app.states(&visited.person, removal),
        AnswerToAnAct::Accepted
    );
    visited.app.waits_for("a member that did not tell", |told| {
        members_that_did_not_tell(told) == Some(vec![identity(&laptop)])
    });
    let is_the_removal =
        |statement: &hanji_trust::Statement| *statement.body() == remove(lost.id());
    visit.goes_on_until(
        &mut visited.relay,
        ("the removal", |visit| {
            visit.statements.iter().any(is_the_removal)
        }),
    );
    let given = visit
        .statements
        .iter()
        .filter(|statement| is_the_removal(statement))
        .cloned()
        .collect::<Vec<_>>();
    visit.channel.give(&given);
    visit.sends(&visited.relay);
    visited.app.waits_for("every member told", |told| {
        members_that_did_not_tell(told) == Some(Vec::new())
    });
}

#[test]
fn a_removal_that_a_member_gives_over_its_channel_is_given_back_over_it() {
    let (lost, laptop) = (Device::named("잃은 맥", 120), Device::named("집 맥북", 121));
    let mut visited = Visited::by_the_personal_group_of("given-back", &[&lost, &laptop]);
    let mut visit = visited.is_asked_by(&laptop).opened();
    let removal = laptop.states_elsewhere(visited.group, (remove(lost.id()), seconds()));
    visit.channel.give(std::slice::from_ref(&removal));
    visit.goes_on_until(
        &mut visited.relay,
        ("the removal", |visit| visit.statements.contains(&removal)),
    );
}

#[test]
fn a_member_that_the_app_reached_told_it_through_the_app() {
    let (lost, laptop) = (Device::named("잃은 맥", 118), Device::named("집 맥북", 119));
    let mut visited = Visited::by_the_personal_group_of("told-the-app", &[&lost, &laptop]);
    let turns_off = Act::Narrow(Narrowing::TurnOff);
    assert_eq!(visited.app.does(&turns_off), AnswerToAnAct::Accepted);
    let removal = (visited.group, remove(lost.id()));
    assert_eq!(
        visited.app.states(&visited.person, removal),
        AnswerToAnAct::Accepted
    );
    visited
        .app
        .waits_for_the_record(GroupKind::Personal, |record| {
            record.removal_of(lost.id()).is_some()
        });
    let record = visited.app.record(GroupKind::Personal).unwrap();
    visited
        .app
        .sends(&FromApp::StatementsOfAMember(StatementsOfAMember {
            member: identity(&laptop),
            statements: bytes_of_statements(record.statements()),
        }));
    visited.app.waits_for("every member told", |told| {
        members_that_did_not_tell(told) == Some(Vec::new())
    });
}
