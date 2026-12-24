#![cfg(test)]

use hanji_channel::EndReason;
use hanji_trust::{ActNumber, Body, GroupKind, NewerVersion, UnknownKind};

use crate::app::App;
use crate::device::{Device, Person};
use crate::kept_channel::{are_attached_now, is_answered};
use crate::trusted::trusted_by_the_holder_of;
use crate::visit::Visit;
use crate::visited::Visited;
use crate::world::seconds;

fn of_a_later_version(may_go_on_without_it: bool) -> Body {
    Body::Unknown(UnknownKind {
        kind: 99,
        may_go_on_without_it,
        content: b"what a later version means".to_vec(),
    })
}

fn is_attached(visited: &mut Visited, device: &Device) -> Visit {
    let mut visit = visited.is_asked_by(device).opened();
    visit.is_greeted(&mut visited.relay);
    visit
}

fn wait_for_the_newer_version(app: &mut App, newer_version: NewerVersion) {
    app.waits_for_the_record(GroupKind::Personal, |record| {
        record.newer_version() == newer_version
    });
}

#[test]
fn a_made_up_statement_of_an_unknown_kind_changes_no_record_and_ends_no_channel() {
    let laptop = Device::named("집 맥북", 190);
    let mut visited = Visited::by_the_personal_group_of("made-up-kind", &[&laptop]);
    let mut visit = is_attached(&mut visited, &laptop);
    let before = trusted_by_the_holder_of(&visited.world);
    let as_the_laptop = Person {
        card: laptop.card().clone(),
        approval: Device::named("낯선 맥", 191).person.approval,
    };
    let made_up = as_the_laptop.states(
        (visited.group, of_a_later_version(false)),
        (seconds(), ActNumber::from_bytes([8; 16])),
    );
    visited.relay.gives(&[made_up]);
    is_attached(&mut visited, &laptop);
    is_answered(&mut visit, &mut visited.relay);
    are_attached_now(&mut visited.app, &[&laptop]);
    assert_eq!(trusted_by_the_holder_of(&visited.world), before);
}

#[test]
fn a_statement_that_a_computer_may_go_on_without_is_told_and_channels_open_as_before() {
    let laptop = Device::named("집 맥북", 192);
    let mut visited = Visited::by_the_personal_group_of("offered-kind", &[&laptop]);
    let mut visit = is_attached(&mut visited, &laptop);
    let before = visited.app.record(GroupKind::Personal).unwrap();
    let later = laptop.states_elsewhere(visited.group, (of_a_later_version(true), seconds()));
    visited.relay.gives(&[later]);
    wait_for_the_newer_version(&mut visited.app, NewerVersion::Offered);
    let after = visited.app.record(GroupKind::Personal).unwrap();
    assert_eq!(after.statements(), before.statements());
    is_answered(&mut visit, &mut visited.relay);
    is_attached(&mut visited, &laptop);
}

#[test]
fn a_statement_that_a_computer_may_not_go_on_without_ends_its_channel_and_opens_none() {
    let laptop = Device::named("집 맥북", 193);
    let mut visited = Visited::by_the_personal_group_of("needed-kind", &[&laptop]);
    let mut visit = is_attached(&mut visited, &laptop);
    let later = laptop.states_elsewhere(visited.group, (of_a_later_version(false), seconds()));
    visited.relay.gives(&[later]);
    assert_eq!(visit.end(&mut visited.relay), EndReason::NewerVersionNeeded);
    wait_for_the_newer_version(&mut visited.app, NewerVersion::NeededToGoOn);
    assert_eq!(visited.is_asked_by(&laptop).refusal(), None);
}
