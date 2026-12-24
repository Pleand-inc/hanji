#![cfg(test)]

use std::path::Path;
use std::time::Duration;

use hanji_protocol::trust::{ActRefusal, AnswerToAnAct};
use hanji_trust::{Act, BYTES_OF_A_SIGNATURE, GroupKind, Statement};

use crate::device::{Device, approve};
use crate::private_parts::{content_of_the_files_in, holds};
use crate::visit::asks;
use crate::world::{World, seconds};

const LONGER_THAN_A_NUMBER_HOLDS: Duration = Duration::from_secs(61);

fn signature_of(statement: &Statement) -> [u8; BYTES_OF_A_SIGNATURE] {
    *statement.to_bytes().last_chunk().unwrap()
}

fn a_file_holds(folder: &Path, statement: &Statement) -> bool {
    content_of_the_files_in(folder)
        .iter()
        .any(|content| holds(content, &signature_of(statement)))
}

#[test]
fn an_approval_after_the_time_of_its_number_is_kept_in_no_file_and_given_to_nobody() {
    let mut world = World::named("late-approval");
    let (laptop, late, in_time) = (
        Device::named("집 맥북", 173),
        Device::named("새 맥", 174),
        Device::named("셋째 맥", 175),
    );
    let mut app = world.app();
    let person = app.sets_up();
    let group = app.founds(&person, GroupKind::Personal);
    let member = (group, approve(laptop.card()));
    assert_eq!(app.states(&person, member), AnswerToAnAct::Accepted);
    let number = app.number();
    let approved_late = person.states((group, approve(late.card())), (seconds(), number));
    world.time_passes(LONGER_THAN_A_NUMBER_HOLDS);

    let mut another = world.app();
    another.turns_it_on(&person);
    let mut relay = world.relay.takes(group, person.id());
    let mut visit = asks(&laptop, (group, &person.card), &mut relay).opened();
    visit.is_greeted(&mut relay);
    assert_eq!(
        app.does(&Act::State(Box::new(approved_late.clone()))),
        AnswerToAnAct::Refused(ActRefusal::NumberNotValid)
    );

    let approved_in_time = (group, approve(in_time.card()));
    assert_eq!(
        another.states(&person, approved_in_time),
        AnswerToAnAct::Accepted
    );
    another.waits_for_the_record(GroupKind::Personal, |record| {
        record.card_of(in_time.id()).is_some()
    });
    let record = another.record(GroupKind::Personal).unwrap();
    assert!(record.card_of(late.id()).is_none());
    let last = record
        .statements()
        .iter()
        .find(|statement| *statement.body() == approve(in_time.card()))
        .unwrap()
        .clone();
    visit.goes_on_until(
        &mut relay,
        ("the approval in time", |visit| {
            visit.statements.contains(&last)
        }),
    );
    let given_to_the_relay = relay.statements_until(|statement| *statement == last);
    assert!(!visit.statements.contains(&approved_late));
    assert!(!given_to_the_relay.contains(&approved_late));
    assert!(a_file_holds(&world.plan.folder, &last));
    for folder in [&world.plan.folder, world.plan.log.parent().unwrap()] {
        assert!(!a_file_holds(folder, &approved_late));
    }
}
