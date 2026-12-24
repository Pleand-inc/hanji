#![cfg(test)]

use crate::world::{
    DAY, Device, Group, START, approve, approve_as_administrator, holds_a_group, ids, lets_in,
    members_of, remove, renew, turns_it_on,
};
use hanji_trust::{Answer, Standing, Way};

#[test]
fn a_place_in_an_organisation_ends_ninety_days_after_its_approval() {
    let (founder, member) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let mut group = Group::organisation(&founder);
    group.takes(&founder)(START + DAY, approve(&member));
    let record = &group.record;
    assert_eq!(
        members_of(record, START + 91 * DAY - 1),
        ids(&[&founder, &member])
    );
    assert_eq!(members_of(record, START + 91 * DAY), [founder.id()]);
    assert_eq!(
        record.standing_at(member.id(), START + 91 * DAY),
        Standing::PlaceEnded
    );
    let member_at_first = record.members_at(START + 2 * DAY)[1];
    assert_eq!(member_at_first.place_signed_at, Some(START + DAY));
}

#[test]
fn one_renewal_of_an_administrator_holds_three_places_for_ninety_days_more() {
    let founder = Device::new(1, "집 맥북");
    let members = [2, 3, 4].map(|number| Device::new(number, "회사 맥"));
    let mut group = Group::organisation(&founder);
    for member in &members {
        group.takes(&founder)(START, approve(member));
    }
    let [first, second, third] = &members;
    group.takes(&founder)(START + 70 * DAY, renew(&[first, second, third]));
    assert_eq!(members_of(&group.record, START + 160 * DAY - 1).len(), 4);
    assert_eq!(members_of(&group.record, START + 160 * DAY), [founder.id()]);
}

#[test]
fn a_renewal_after_the_end_of_a_place_brings_it_back() {
    let (founder, member) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let mut group = Group::organisation(&founder);
    group.takes(&founder)(START, approve(&member));
    assert!(!group.record.admits(member.id(), START + 100 * DAY));
    group.takes(&founder)(START + 100 * DAY, renew(&[&member]));
    assert!(group.record.admits(member.id(), START + 100 * DAY));
}

#[test]
fn a_member_does_not_renew_its_own_place() {
    let (founder, member) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let mut group = Group::organisation(&founder);
    group.takes(&founder)(START, approve(&member));
    let before = group.record.to_bytes();
    group.takes(&member)(START + 80 * DAY, renew(&[&member]));
    assert_eq!(group.record.to_bytes(), before);
    assert!(!group.record.admits(member.id(), START + 90 * DAY));
}

#[test]
fn a_place_in_a_personal_group_and_the_place_of_an_administrator_do_not_end() {
    let (founder, second) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let mut personal = Group::personal(&founder);
    personal.takes(&founder)(START, approve(&second));
    let mut organisation = Group::organisation(&founder);
    organisation.takes(&founder)(START, approve_as_administrator(&second));
    for group in [personal, organisation] {
        let members = group.record.members_at(START + 400 * DAY);
        assert_eq!(members.len(), 2);
        assert!(
            members
                .iter()
                .all(|member| member.place_signed_at.is_none())
        );
    }
}

#[test]
fn a_clock_that_was_set_back_counts_as_no_earlier_than_what_an_administrator_signed() {
    let own = Device::new(1, "집 맥북");
    let (late, renewed) = (Device::new(2, "회사 맥"), Device::new(3, "맥 미니"));
    let mut group = Group::organisation(&own);
    group.takes(&own)(START + 5 * DAY, approve(&late));
    group.takes(&own)(START + 6 * DAY, approve(&renewed));
    let way = Way {
        group: group.id,
        device: late.id(),
    };
    let set_back = START;
    let before = turns_it_on(&holds_a_group(&own, &group), &own);
    assert_eq!(before.answer_to(way, set_back), Answer::NotLetIn);

    group.takes(&own)(START + 100 * DAY, renew(&[&renewed]));
    let after = turns_it_on(&holds_a_group(&own, &group), &own);
    assert_eq!(after.answer_to(way, set_back), Answer::NotAMember);
}

#[test]
fn a_clock_that_is_behind_is_moved_by_no_statement_that_is_not_of_an_administrator_that_counts() {
    let (own, removed) = (Device::new(1, "집 맥북"), Device::new(2, "관리자 맥"));
    let (member, jisu) = (Device::new(3, "회사 맥"), Device::new(4, "지수의 맥"));
    let (clock, today) = (START, START + 100 * DAY);
    let mut group = Group::organisation(&own);
    group.takes(&own)(START, approve_as_administrator(&removed));
    group.takes(&own)(START, approve(&member));
    group.takes(&own)(today - 96 * DAY, remove(&removed));
    group.takes(&own)(today - 95 * DAY, approve(&jisu));
    let mut trust = lets_in(
        &turns_it_on(&holds_a_group(&own, &group), &own),
        &own,
        &jisu,
    );

    for statement in [
        removed.states(group.id)(today, renew(&[&member])),
        member.states(group.id)(today, remove(&member)),
    ] {
        assert_eq!(
            trust.take(vec![statement.clone()], clock),
            [statement.identity()]
        );
        let way = Way {
            group: group.id,
            device: jisu.id(),
        };
        assert_eq!(trust.answer_to(way, clock), Answer::Open);
    }
}
