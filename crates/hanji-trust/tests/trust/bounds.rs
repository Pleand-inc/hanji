#![cfg(test)]

use crate::world::{
    DAY, Device, Group, START, approve, approve_as_administrator, at, holds_a_group,
    make_administrator, members_of, remove, renew, states,
};
use hanji_trust::{Body, Record, Refusal, Standing, Statement};
use std::collections::BTreeSet;

fn after_the_first(count: usize) -> impl Iterator<Item = u64> {
    (START + 10..).take(count)
}

fn renewals(signer: &Device, group: &Group, count: usize) -> Vec<Statement> {
    after_the_first(count)
        .map(|time| signer.states(group.id)(time, renew(&[signer])))
        .collect()
}

fn removals_of_strangers(signer: &Device, group: &Group, count: usize) -> Vec<Statement> {
    after_the_first(count)
        .zip(1_000..)
        .map(|(time, stranger)| {
            let body = remove(&Device::new(stranger, "낯선 맥"));
            signer.states(group.id)(time, body)
        })
        .collect()
}

fn full_personal_group(founder: &Device) -> Group {
    let mut group = Group::personal(founder);
    let approvals = (2..=64)
        .zip(START + 1..)
        .map(|(number, time)| founder.states(group.id)(time, approve(&Device::new(number, "맥"))))
        .collect();
    group.record.take(approvals);
    group
}

#[test]
fn a_group_has_at_most_sixty_four_members() {
    let founder = Device::new(1, "집 맥북");
    let mut group = full_personal_group(&founder);
    let members = group.members();
    assert_eq!(members.len(), 64);

    let trust = holds_a_group(&founder, &group);
    let one_more = Device::new(65, "맥 미니");
    let approval = founder.states(group.id)(START + DAY, approve(&one_more));
    let refusal = |statement: &Statement| trust.after(&states(statement), at(START + DAY)).err();
    assert_eq!(refusal(&approval), Some(Refusal::GroupIsFull));
    let of_a_member = founder.states(group.id)(START + DAY, approve(&Device::new(2, "맥")));
    assert_eq!(refusal(&of_a_member), None);

    group.record.take(vec![approval]);
    assert_eq!(group.members(), members);
    assert_eq!(
        group.record.standing_at(one_more.id(), START + DAY),
        Standing::BeyondTheBound
    );
    let removed = Device::new(2, "맥");
    group.takes(&founder)(START + 2 * DAY, remove(&removed));
    assert!(group.members().contains(&one_more.id()));

    let of_a_removed_one = founder.states(group.id)(START + 3 * DAY, approve(&removed));
    let full_again = holds_a_group(&founder, &group);
    assert_eq!(
        full_again
            .after(&states(&of_a_removed_one), at(START + DAY))
            .err(),
        Some(Refusal::DeviceWasRemoved)
    );
}

#[test]
fn a_record_of_768_statements_takes_a_removal_of_a_person_and_nothing_else() {
    let (founder, member) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let mut group = Group::organisation(&founder);
    group.takes(&founder)(START + 1, approve(&member));
    group.record.take(renewals(&founder, &group, 765));
    let new = Device::new(3, "맥 미니");
    let approval = founder.states(group.id)(START + DAY, approve(&new));
    let with_one_place = holds_a_group(&founder, &group)
        .after(&states(&approval), at(START + DAY))
        .unwrap();
    assert!(
        with_one_place
            .record_of(group.id)
            .unwrap()
            .admits(new.id(), START + DAY)
    );

    group.takes(&founder)(START + 2, renew(&[&member]));
    assert_eq!(group.record.count_of_statements(), 768);
    let trust = holds_a_group(&founder, &group);
    for body in [
        approve(&new),
        renew(&[&member]),
        make_administrator(&member),
    ] {
        let statement = founder.states(group.id)(START + DAY, body);
        assert_eq!(
            trust.after(&states(&statement), at(START + DAY)).err(),
            Some(Refusal::RecordIsFull)
        );
    }
    let removal = founder.states(group.id)(START + DAY, remove(&member));
    let after = trust.after(&states(&removal), at(START + DAY)).unwrap();
    let record = after.record_of(group.id).unwrap();
    assert_eq!(record.count_of_statements(), 769);
    assert_eq!(members_of(record, START + DAY), [founder.id()]);
}

#[test]
fn a_full_record_takes_a_removal_that_arrives_in_the_place_of_what_was_signed_last() {
    let (founder, other) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let mut group = Group::organisation(&founder);
    let approved = group.takes(&founder)(START + 1, approve_as_administrator(&other));
    let renewals = renewals(&founder, &group, 767);
    let removals = removals_of_strangers(&founder, &group, 255);
    group
        .record
        .take([renewals.clone(), removals.clone()].concat());
    assert_eq!(group.record.count_of_statements(), 1_024);

    let of_a_person = founder.states(group.id)(START + DAY, remove(&other));
    assert_eq!(
        holds_a_group(&founder, &group)
            .after(&states(&of_a_person), at(START + DAY))
            .err(),
        Some(Refusal::RecordIsFull)
    );

    let arriving = other.states(group.id)(START + DAY, remove(&Device::new(3, "헌 맥")));
    let signed_last = renewals.last().unwrap();
    let every_one = [
        vec![arriving.clone(), approved],
        removals,
        renewals.clone(),
        vec![group.founded.clone()],
    ]
    .concat();
    assert_eq!(
        group.record.take(vec![arriving.clone()]),
        [arriving.identity()]
    );
    let held = identities(&group.record);
    assert_eq!(held.len(), 1_023);
    assert!(!held.contains(&signed_last.identity()));

    let at_once = Record::of(every_one).unwrap();
    assert_eq!(identities(&at_once), held);
}

fn identities(record: &Record) -> BTreeSet<hanji_trust::StatementId> {
    record
        .statements()
        .iter()
        .map(Statement::identity)
        .collect()
}

#[test]
fn two_records_that_pass_the_bounds_together_become_one_and_the_same() {
    let founder = Device::new(1, "집 맥북");
    let group = Group::personal(&founder);
    let approvals = (0..800)
        .zip(START + 1..)
        .map(|(place, time)| {
            let device = Device::new(2 + place % 69, "맥");
            founder.states(group.id)(time, approve(&device))
        })
        .collect::<Vec<_>>();
    let is_of_the_first_half = |statement: &&Statement| statement.signed_at().is_multiple_of(2);
    let mut one = group.record.clone();
    one.take(
        approvals
            .iter()
            .filter(is_of_the_first_half)
            .cloned()
            .collect(),
    );
    let mut other = group.record;
    other.take(
        approvals
            .iter()
            .filter(|statement| !is_of_the_first_half(statement))
            .cloned()
            .collect(),
    );
    let of_the_one = one.to_give();
    one.take(other.to_give());
    other.take(of_the_one);

    assert_eq!(one.to_bytes(), other.to_bytes());
    let kept = approvals[..768]
        .iter()
        .map(Statement::identity)
        .collect::<BTreeSet<_>>();
    assert_eq!(identities(&one), kept);
    let first = (1..=64)
        .map(|number| Device::new(number, "맥").id())
        .collect::<Vec<_>>();
    assert_eq!(members_of(&one, START + DAY), first);
    assert_eq!(members_of(&other, START + DAY), first);
}

fn personal_group_of_a_hundred_statements(founder: &Device, member: &Device) -> Group {
    let mut group = Group::personal(founder);
    let approvals = after_the_first(99)
        .map(|time| founder.states(group.id)(time, approve(member)))
        .collect();
    group.record.take(approvals);
    assert_eq!(group.record.count_of_statements(), 100);
    group
}

#[test]
fn what_waits_longest_gives_way_to_a_new_statement_that_has_to_wait() {
    let (founder, member) = (Device::new(1, "맥 미니"), Device::new(2, "거실 맥"));
    let (not_approved_yet, new) = (Device::new(3, "회사 맥"), Device::new(4, "집 맥북"));
    let mut group = personal_group_of_a_hundred_statements(&founder, &member);
    let waiting = renewals(&Device::new(9, "낯선 맥"), &group, 924);
    group.record.take(waiting);
    assert_eq!(group.record.count_of_waiting(), 924);

    group.takes(&not_approved_yet)(START + 2 * DAY, approve(&new));
    assert_eq!(group.record.count_of_waiting(), 924);
    assert!(!group.members().contains(&new.id()));
    group.takes(&founder)(START + DAY, approve(&not_approved_yet));
    assert!(group.members().contains(&new.id()));
}

#[test]
fn what_waits_longest_gives_way_to_a_removal() {
    let (founder, member) = (Device::new(1, "집 맥북"), Device::new(2, "맥 미니"));
    let (longest, next) = (Device::new(3, "지수의 맥"), Device::new(4, "회사 맥"));
    let mut group = personal_group_of_a_hundred_statements(&founder, &member);

    let of_the_longest = longest.states(group.id)(START + 2 * DAY, approve(&member));
    let of_the_next = next.states(group.id)(START + 2 * DAY, approve(&member));
    let mut arriving = vec![of_the_longest.clone(), of_the_next.clone()];
    arriving.extend(renewals(&Device::new(9, "낯선 맥"), &group, 922));
    group.record.take(arriving);
    assert_eq!(group.record.count_of_waiting(), 924);

    group.takes(&founder)(START + DAY, remove(&Device::new(5, "헌 맥")));
    let approvals = [&longest, &next]
        .map(|device| founder.states(group.id)(START + DAY, approve(device)))
        .to_vec();
    group.record.take(approvals);

    let held = identities(&group.record);
    assert!(held.contains(&of_the_next.identity()));
    assert!(!held.contains(&of_the_longest.identity()));
}

#[test]
fn statements_of_unknown_signers_wait_within_the_bound_and_keep_no_removal_out() {
    let (founder, member) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let mut group = Group::organisation(&founder);
    group.takes(&founder)(START + 1, approve(&member));
    group.record.take(renewals(&founder, &group, 98));
    assert_eq!(group.record.count_of_statements(), 100);
    let members = group.members();

    let stranger = Device::new(9, "낯선 맥");
    let signature = stranger.signs_with_the_approval_key(b"");
    for many in 0..10_u64 {
        let arriving = (0..1_000)
            .map(|time| {
                let body = Body::Renew(vec![member.id()]);
                let draft = stranger.draft(group.id)(many * 1_000 + time, body);
                draft.signed_with(&signature).unwrap()
            })
            .collect();
        group.record.take(arriving);
        assert_eq!(group.record.count_of_waiting(), 924);
        assert_eq!(group.members(), members);
    }
    group.takes(&founder)(START + DAY, remove(&member));
    assert_eq!(group.members(), [founder.id()]);
    assert_eq!(group.record.count_of_waiting(), 923);
}
