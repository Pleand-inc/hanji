#![cfg(test)]

use crate::world::{
    DAY, Device, Group, START, approve, approve_as_administrator, at, holds_a_group, ids,
    make_administrator, members_of, renew, states, turns_it_on,
};
use hanji_trust::{Answer, GroupKind, Record, Refusal, Trust, Way};

const APPROVED_AT: u64 = START + 1;
const NOW: u64 = START + DAY;
const END_OF_THE_PLACES: u64 = APPROVED_AT + 90 * DAY;

fn organisation_of(administrator: &Device, members: &[&Device]) -> Group {
    let mut group = Group::organisation(administrator);
    for member in members {
        group.takes(administrator)(APPROVED_AT, approve(member));
    }
    group
}

#[test]
fn the_members_that_are_left_keep_their_places_until_these_end_and_add_no_device() {
    let lost = Device::new(1, "관리자 맥");
    let (jisu, minho) = (Device::new(2, "지수의 맥"), Device::new(3, "민호의 맥"));
    let new = Device::new(4, "새 맥");
    let mut group = organisation_of(&lost, &[&jisu, &minho]);
    let before = group.record.to_bytes();
    for member in [&jisu, &minho] {
        let trust = holds_a_group(member, &group);
        for body in [
            approve(&new),
            approve_as_administrator(&new),
            make_administrator(member),
            renew(&[&jisu, &minho]),
        ] {
            let statement = group.takes(member)(NOW, body);
            assert_eq!(
                trust.after(&states(&statement), at(NOW)).err(),
                Some(Refusal::NotAllowedToSign)
            );
        }
    }
    assert_eq!(group.record.to_bytes(), before);
    assert_eq!(
        members_of(&group.record, END_OF_THE_PLACES - 1),
        ids(&[&lost, &jisu, &minho])
    );
    assert_eq!(members_of(&group.record, END_OF_THE_PLACES), [lost.id()]);
}

#[test]
fn the_organisation_founds_a_new_group_in_which_the_lost_administrator_is_a_stranger() {
    let (lost, jisu) = (Device::new(1, "관리자 맥"), Device::new(2, "지수의 맥"));
    let before = organisation_of(&lost, &[&jisu]);
    let jisu_anew = Device::new(12, "지수의 맥");
    let minho = Device::new(13, "민호의 맥");
    let mut group = Group::organisation(&jisu_anew);
    let founded = Trust::of_a_new_device(*jisu_anew.card.keys())
        .after(&states(&group.founded), at(NOW))
        .unwrap();
    assert_ne!(group.id, before.id);
    assert_eq!(
        founded.record(GroupKind::Organisation).map(Record::group),
        Some(group.id)
    );
    let approval = group.takes(&jisu_anew)(NOW, approve(&minho));
    let trust = founded.after(&states(&approval), at(NOW)).unwrap();
    let record = trust.record(GroupKind::Organisation).unwrap();
    assert_eq!(members_of(record, NOW), ids(&[&jisu_anew, &minho]));
    assert!(record.is_administrator(jisu_anew.id()));
    let way = Way {
        group: group.id,
        device: lost.id(),
    };
    let open = turns_it_on(&trust, &jisu_anew);
    assert_eq!(open.answer_to(way, NOW), Answer::Nothing);
}
