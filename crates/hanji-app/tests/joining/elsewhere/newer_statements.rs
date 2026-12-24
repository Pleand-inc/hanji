#![cfg(test)]

use std::slice;

use hanji_channel::EndReason;
use hanji_trust::{ActNumber, Body, UnknownKind};

use super::clocks_of_a_test::seconds;
use super::device::{Device, Person};
use super::world_with_others::{AT_WORK, WorldWithOthers};

const NEWER_VERSION_IS_NEEDED: &str = "hanji의 새 버전이 필요해요. hanji를 업데이트해 주세요";

fn of_a_later_version(may_go_on_without_it: bool) -> Body {
    Body::Unknown(UnknownKind {
        kind: 99,
        may_go_on_without_it,
        content: b"what a later version means".to_vec(),
    })
}

fn attached() -> WorldWithOthers {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others
}

fn a_key_arrives(others: &mut WorldWithOthers, (key, typed): (&str, &[u8])) {
    others.world.type_text(key);
    others.wait_until("a key at the other computer", |others| {
        others.computer(AT_WORK).holder.typed_into(10) == typed
    });
}

#[test]
fn a_made_up_statement_of_an_unknown_kind_changes_neither_the_screen_nor_the_channel() {
    let mut others = attached();
    let forger = Device::named("낯선 맥", 98);
    let as_the_member = Person {
        card: others.computer(AT_WORK).device.card().clone(),
        approval: forger.person.approval.clone(),
    };
    let group = others.trust.personal.as_ref().unwrap().group();
    let made_up = as_the_member.states(
        (group, of_a_later_version(false)),
        (seconds(), ActNumber::from_bytes([9; 16])),
    );
    others
        .computer_mut(AT_WORK)
        .takes_statements_along(slice::from_ref(&made_up));
    others.wait_until("the statement at the own holder", |others| {
        !others.trust.heard.is_empty()
    });
    let record = others.trust.personal.as_mut().unwrap();
    let before = record.to_give();
    record.take(vec![made_up]);
    assert_eq!(record.to_give(), before);
    others.trust.tell_everything();
    others.steps(20);
    assert_eq!(others.world.notice(), None);
    assert!(others.world.rows_shown(0).iter().any(|row| row == AT_WORK));
    a_key_arrives(&mut others, ("a", b"a"));
    assert_eq!(others.computer(AT_WORK).ended, []);
    assert_eq!(others.computer(AT_WORK).count_of_the_openings, 1);
}

#[test]
fn the_app_asks_for_a_newer_version_and_opens_channels_as_before_when_it_may_go_on() {
    let mut others = attached();
    others.states(AT_WORK, of_a_later_version(true));
    others.wait_for_the_notice(NEWER_VERSION_IS_NEEDED);
    a_key_arrives(&mut others, ("a", b"a"));
    assert_eq!(others.computer(AT_WORK).ended, []);

    others.choose_this_computer();
    others.wait_until("the end of the channel", |others| {
        !others.computer(AT_WORK).has_an_open_channel()
    });
    others.attach_to(AT_WORK);
    a_key_arrives(&mut others, ("b", b"ab"));
    assert_eq!(others.world.notice(), Some(NEWER_VERSION_IS_NEEDED));
    assert_eq!(others.computer(AT_WORK).count_of_the_openings, 2);
}

#[test]
fn the_app_closes_its_channel_and_opens_none_when_it_may_not_go_on() {
    let mut others = attached();
    others.states(AT_WORK, of_a_later_version(false));
    others.wait_for_the_notice(NEWER_VERSION_IS_NEEDED);
    others.wait_until("the end of the channel", |others| {
        !others.computer(AT_WORK).has_an_open_channel()
    });
    assert_eq!(
        others.computer(AT_WORK).ended,
        [EndReason::NewerVersionNeeded]
    );
    others.choose(AT_WORK);
    others.steps(100);
    assert_eq!(others.world.notice(), Some(NEWER_VERSION_IS_NEEDED));
    assert_eq!(others.computer(AT_WORK).count_of_the_openings, 1);
}
