#![cfg(test)]

use crate::world::{
    DAY, Device, Group, START, approve, approve_as_administrator, at, holds_a_group, ids,
    make_administrator, members_of, remove, remove_and_keep, renew, states,
};
use hanji_trust::bytes::Unreadable;
use hanji_trust::{Body, Record, Refusal, Standing, StatementId};

#[test]
fn a_member_removes_the_founder_and_the_devices_that_the_removal_keeps_stay() {
    let (founder, second, third) = (
        Device::new(1, "집 맥북"),
        Device::new(2, "회사 맥"),
        Device::new(3, "맥 미니"),
    );
    let mut group = Group::personal(&founder);
    let approved = group.takes(&founder)(START + 1, approve(&second));
    group.takes(&second)(START + 2, approve(&third));
    group.takes(&second)(START + 3, remove_and_keep(&founder, &[approved.identity()]));
    assert_eq!(group.members(), ids(&[&second, &third]));
    assert_eq!(
        group.record.standing_at(founder.id(), START),
        Standing::Removed
    );
}

#[test]
fn a_removed_device_does_not_come_back_by_its_old_keys_and_does_by_new_ones() {
    let (founder, lost) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let mut group = Group::personal(&founder);
    group.takes(&founder)(START + 1, approve(&lost));
    group.takes(&founder)(START + 2, remove(&lost));

    let again = founder.states(group.id)(START + 3, approve(&lost));
    let trust = holds_a_group(&founder, &group);
    assert_eq!(
        trust.after(&states(&again), at(START + DAY)).err(),
        Some(Refusal::DeviceWasRemoved)
    );
    group.record.take(vec![again]);
    assert_eq!(group.members(), [founder.id()]);

    let with_new_keys = Device::new(3, "회사 맥");
    group.takes(&founder)(START + 4, approve(&with_new_keys));
    assert_eq!(group.members(), ids(&[&founder, &with_new_keys]));
}

#[test]
fn a_removed_device_stays_out_whatever_arrives_before_or_after_the_removal() {
    let (founder, removed) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let id = Group::organisation(&founder).id;
    let widening = [
        founder.states(id)(START + 1, approve(&removed)),
        founder.states(id)(START + 3, renew(&[&removed])),
        founder.states(id)(START + 4, make_administrator(&removed)),
    ];
    let removal = founder.states(id)(START + 2, remove(&removed));
    for place_of_the_removal in 0..=widening.len() {
        let mut arriving = widening.to_vec();
        arriving.insert(place_of_the_removal, removal.clone());
        let mut group = Group::organisation(&founder);
        for statement in arriving {
            group.record.take(vec![statement]);
        }
        assert_eq!(group.members(), [founder.id()], "{place_of_the_removal}");
        assert!(!group.record.is_administrator(removed.id()));
        assert_eq!(group.record.removal_of(removed.id()), Some(&removal));
    }
}

#[test]
fn a_removal_that_keeps_nothing_takes_each_device_that_rests_on_the_removed_one() {
    let (founder, lost) = (Device::new(1, "집 맥북"), Device::new(2, "잃은 맥"));
    let (of_the_thief, further) = (Device::new(3, "도둑의 맥"), Device::new(4, "더 먼 맥"));
    let mut group = Group::personal(&founder);
    group.takes(&founder)(START + 1, approve(&lost));
    group.takes(&lost)(START + 2, approve(&of_the_thief));
    group.takes(&of_the_thief)(START + 3, approve(&further));
    assert_eq!(group.members().len(), 4);
    group.takes(&founder)(START + 4, remove(&lost));
    assert_eq!(group.members(), [founder.id()]);
    assert_eq!(
        group.record.standing_at(further.id(), START),
        Standing::NoLongerApproved
    );
}

#[test]
fn an_approval_of_a_removed_device_that_comes_after_the_removal_counts_for_nothing() {
    let (founder, lost, of_the_thief) = (
        Device::new(1, "집 맥북"),
        Device::new(2, "잃은 맥"),
        Device::new(3, "도둑의 맥"),
    );
    let mut group = Group::personal(&founder);
    group.takes(&founder)(START + 1, approve(&lost));
    group.takes(&founder)(START + 4, remove(&lost));
    group.takes(&lost)(START + 2, approve(&of_the_thief));
    assert_eq!(group.members(), [founder.id()]);
}

#[test]
fn a_removal_keeps_at_most_122_statements() {
    let (founder, lost) = (Device::new(1, "집 맥북"), Device::new(2, "잃은 맥"));
    let mut group = Group::personal(&founder);
    let removal_that_keeps = |count| {
        let body = remove_and_keep(&lost, &vec![StatementId::from_bytes([9; 32]); count]);
        let draft = founder.draft(group.id)(START + 1, body);
        draft.signed_with(&founder.signs_with_the_approval_key(&draft.text()?))
    };
    let (longest, too_long) = (removal_that_keeps(122).unwrap(), removal_that_keeps(123));

    assert_eq!(
        group.record.take(vec![longest.clone()]),
        [longest.identity()]
    );
    assert!(matches!(too_long, Err(Unreadable::TooLong)));
}

#[test]
fn when_two_removals_name_one_device_what_both_keep_stays() {
    let (founder, other, lost) = (
        Device::new(1, "집 맥북"),
        Device::new(2, "맥 미니"),
        Device::new(3, "잃은 맥"),
    );
    let (kept_by_both, kept_by_one) = (Device::new(4, "회사 맥"), Device::new(5, "거실 맥"));
    let mut group = Group::personal(&founder);
    group.takes(&founder)(START + 1, approve(&other));
    group.takes(&founder)(START + 2, approve(&lost));
    let first = group.takes(&lost)(START + 3, approve(&kept_by_both)).identity();
    let second = group.takes(&lost)(START + 4, approve(&kept_by_one)).identity();
    group.takes(&founder)(START + 5, remove_and_keep(&lost, &[first, second]));
    assert_eq!(
        group.members(),
        ids(&[&founder, &other, &kept_by_both, &kept_by_one])
    );
    group.takes(&other)(START + 6, remove_and_keep(&lost, &[first]));
    assert_eq!(group.members(), ids(&[&founder, &other, &kept_by_both]));
}

struct AfterAnAdministrator {
    record: Record,
    renewed: Device,
    made: Device,
    let_in: Device,
}

fn removal_of_an_administrator(keeps_two: bool) -> AfterAnAdministrator {
    let (founder, removed) = (Device::new(1, "집 맥북"), Device::new(2, "관리자 맥"));
    let (renewed, made) = (Device::new(3, "회사 맥"), Device::new(4, "거실 맥"));
    let let_in = Device::new(5, "지수의 맥");
    let mut group = Group::organisation(&founder);
    group.takes(&founder)(START, approve_as_administrator(&removed));
    group.takes(&founder)(START, approve(&renewed));
    group.takes(&founder)(START, approve(&made));
    group.takes(&removed)(START + 40 * DAY, approve(&let_in));
    let renewal = group.takes(&removed)(START + 50 * DAY, renew(&[&renewed]));
    let making = group.takes(&removed)(START + 51 * DAY, make_administrator(&made));
    let kept = if keeps_two {
        vec![renewal.identity(), making.identity()]
    } else {
        Vec::new()
    };
    group.takes(&founder)(START + 60 * DAY, remove_and_keep(&removed, &kept));
    AfterAnAdministrator {
        record: group.record,
        renewed,
        made,
        let_in,
    }
}

#[test]
fn a_removal_keeps_a_renewal_and_an_administrator() {
    let after = removal_of_an_administrator(true);
    assert!(
        after
            .record
            .admits(after.renewed.id(), START + 140 * DAY - 1)
    );
    assert!(!after.record.admits(after.renewed.id(), START + 140 * DAY));
    assert!(after.record.is_administrator(after.made.id()));
    assert!(!after.record.admits(after.let_in.id(), START + 61 * DAY));
}

#[test]
fn a_removal_that_keeps_nothing_of_an_administrator_takes_back_what_it_gave() {
    let after = removal_of_an_administrator(false);
    assert!(!after.record.admits(after.let_in.id(), START + 61 * DAY));
    assert!(
        after
            .record
            .admits(after.renewed.id(), START + 90 * DAY - 1)
    );
    assert!(!after.record.admits(after.renewed.id(), START + 90 * DAY));
    assert!(after.record.admits(after.made.id(), START + 61 * DAY));
    assert!(!after.record.is_administrator(after.made.id()));
}

#[test]
fn a_removal_takes_back_what_an_administrator_gave_that_the_removed_one_approved() {
    let (founder, removed) = (Device::new(1, "맥 미니"), Device::new(2, "관리자 맥"));
    let further = Device::new(3, "회사 맥");
    let (renewed, made) = (Device::new(4, "지수의 맥"), Device::new(5, "집 맥북"));
    let mut group = Group::organisation(&founder);
    group.takes(&founder)(START, approve_as_administrator(&removed));
    group.takes(&founder)(START, approve(&renewed));
    group.takes(&founder)(START, approve(&made));
    group.takes(&removed)(START + 10 * DAY, approve_as_administrator(&further));
    group.takes(&further)(START + 50 * DAY, renew(&[&renewed]));
    group.takes(&further)(START + 51 * DAY, make_administrator(&made));
    assert!(group.record.admits(renewed.id(), START + 90 * DAY));
    assert!(group.record.is_administrator(made.id()));

    group.takes(&founder)(START + 60 * DAY, remove(&removed));
    assert_eq!(
        members_of(&group.record, START + 90 * DAY - 1),
        ids(&[&founder, &renewed, &made])
    );
    assert!(!group.record.admits(renewed.id(), START + 90 * DAY));
    assert!(!group.record.is_administrator(made.id()));
}

#[test]
fn a_removal_by_a_device_that_the_removed_one_let_in_holds_in_either_order() {
    let (founder, lost) = (Device::new(1, "집 맥북"), Device::new(2, "잃은 맥"));
    let (of_the_thief, member) = (Device::new(3, "도둑의 맥"), Device::new(4, "회사 맥"));
    let mut group = Group::personal(&founder);
    group.takes(&founder)(START + 1, approve(&lost));
    group.takes(&founder)(START + 2, approve(&member));
    group.takes(&lost)(START + 3, approve(&of_the_thief));
    let removals = [
        of_the_thief.states(group.id)(START + 4, remove(&member)),
        founder.states(group.id)(START + 5, remove(&lost)),
    ];
    for order in [[0, 1], [1, 0]] {
        let mut record = group.record.clone();
        for place in order {
            record.take(vec![removals[place].clone()]);
        }
        assert_eq!(members_of(&record, START + DAY), [founder.id()]);
    }
}

#[test]
fn two_members_that_remove_each_other_are_both_out() {
    let (founder, one, other) = (
        Device::new(1, "집 맥북"),
        Device::new(2, "회사 맥"),
        Device::new(3, "맥 미니"),
    );
    let mut group = Group::personal(&founder);
    group.takes(&founder)(START + 1, approve(&one));
    group.takes(&founder)(START + 2, approve(&other));
    let removals = [
        one.states(group.id)(START + 3, remove(&other)),
        other.states(group.id)(START + 4, remove(&one)),
    ];
    for order in [[0, 1], [1, 0]] {
        let mut record = group.record.clone();
        for place in order {
            record.take(vec![removals[place].clone()]);
        }
        assert_eq!(members_of(&record, START + DAY), [founder.id()]);
    }
}

#[test]
fn a_device_that_removed_itself_names_the_statement_to_the_screen() {
    let (founder, member) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let mut group = Group::personal(&founder);
    group.takes(&founder)(START + 1, approve(&member));
    assert_eq!(group.record.removal_of(member.id()), None);
    let removal = group.takes(&member)(START + 2, remove(&member));
    let found = group.record.removal_of(member.id()).unwrap();
    assert_eq!(found, &removal);
    assert!(matches!(found.body(), Body::Remove(removal) if removal.device == member.id()));
}
