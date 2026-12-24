#![cfg(test)]

use crate::world::{
    DAY, Device, Group, START, approve, approve_as_administrator, holds_a_group, ids,
    make_administrator, members_of, remove, remove_and_keep, renew,
};
use hanji_trust::{GroupKind, Record, Standing, Statement};

struct Shuffler {
    state: u64,
}

impl Shuffler {
    fn below(&mut self, bound: usize) -> usize {
        self.state = self
            .state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.state >> 33).unwrap() % bound
    }

    fn shuffle(&mut self, statements: &mut [Statement]) {
        for place in (1..statements.len()).rev() {
            statements.swap(place, self.below(place + 1));
        }
    }
}

#[test]
fn a_founded_group_has_its_founder_as_the_one_member() {
    let founder = Device::new(1, "집 맥북");
    let personal = Group::personal(&founder).record;
    assert_eq!(members_of(&personal, START + DAY), [founder.id()]);
    assert_eq!(personal.kind(), GroupKind::Personal);
    assert_eq!(personal.administrators_at(START + DAY), []);

    let organisation = Group::organisation(&founder).record;
    assert_eq!(members_of(&organisation, START + DAY), [founder.id()]);
    assert_eq!(organisation.administrators_at(START + DAY), [founder.id()]);
    assert_eq!(organisation.founding().name, "플랜드");
}

#[test]
fn every_member_of_a_personal_group_approves() {
    let (founder, second, third) = (
        Device::new(1, "집 맥북"),
        Device::new(2, "회사 맥"),
        Device::new(3, "맥 미니"),
    );
    let mut group = Group::personal(&founder);
    group.takes(&founder)(START + 1, approve(&second));
    group.takes(&second)(START + 2, approve(&third));
    assert_eq!(group.members(), ids(&[&founder, &second, &third]));
}

#[test]
fn an_administrator_alone_approves_in_an_organisation() {
    let (founder, member, new) = (
        Device::new(1, "집 맥북"),
        Device::new(2, "회사 맥"),
        Device::new(3, "맥 미니"),
    );
    let mut group = Group::organisation(&founder);
    group.takes(&founder)(START + 1, approve(&member));
    group.takes(&member)(START + 2, approve(&new));
    assert_eq!(group.members(), ids(&[&founder, &member]));
    assert_eq!(
        group.record.standing_at(new.id(), START),
        Standing::Stranger
    );

    group.takes(&founder)(START + 3, approve(&new));
    assert_eq!(group.members(), ids(&[&founder, &member, &new]));
}

#[test]
fn a_member_makes_no_administrator_of_itself_or_of_another_one() {
    let (founder, member, other) = (
        Device::new(1, "집 맥북"),
        Device::new(2, "회사 맥"),
        Device::new(3, "맥 미니"),
    );
    let mut group = Group::organisation(&founder);
    group.takes(&founder)(START + 1, approve(&member));
    group.takes(&founder)(START + 2, approve(&other));
    let before = group.record.to_bytes();
    group.takes(&member)(START + 3, make_administrator(&member));
    group.takes(&member)(START + 4, make_administrator(&other));
    assert_eq!(group.record.to_bytes(), before);
    assert_eq!(group.record.administrators_at(START + DAY), [founder.id()]);
}

#[test]
fn an_administrator_makes_another_one_at_its_approval_or_later() {
    let founder = Device::new(1, "집 맥북");
    for made_later in [false, true] {
        let (member, new) = (Device::new(2, "회사 맥"), Device::new(3, "맥 미니"));
        let mut group = Group::organisation(&founder);
        if made_later {
            group.takes(&founder)(START + 1, approve(&member));
            group.takes(&founder)(START + 2, make_administrator(&member));
        } else {
            group.takes(&founder)(START + 1, approve_as_administrator(&member));
        }
        group.takes(&member)(START + 3, approve(&new));
        assert_eq!(group.members(), ids(&[&founder, &member, &new]));
        assert!(group.record.is_administrator(member.id()));
        assert!(!group.record.is_administrator(new.id()));
    }
}

#[test]
fn a_personal_group_has_no_administrator_and_no_renewal() {
    let (founder, second) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let mut group = Group::personal(&founder);
    group.takes(&founder)(START + 1, approve_as_administrator(&second));
    let before = group.record.to_bytes();
    group.takes(&founder)(START + 2, make_administrator(&second));
    group.takes(&founder)(START + 3, renew(&[&second]));
    assert_eq!(group.record.to_bytes(), before);
    assert_eq!(group.record.administrators_at(START + DAY), []);
}

#[test]
fn an_approval_waits_for_the_approval_of_its_signer() {
    let (founder, second, third) = (
        Device::new(1, "집 맥북"),
        Device::new(2, "회사 맥"),
        Device::new(3, "맥 미니"),
    );
    let mut group = Group::personal(&founder);
    group.takes(&second)(START + 2, approve(&third));
    assert_eq!(group.members(), [founder.id()]);
    assert_eq!(group.record.count_of_waiting(), 1);

    group.takes(&founder)(START + 1, approve(&second));
    assert_eq!(group.members(), ids(&[&founder, &second, &third]));
    assert_eq!(group.record.count_of_waiting(), 0);
}

#[test]
fn a_statement_that_is_held_changes_nothing() {
    let (founder, second) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let mut group = Group::personal(&founder);
    let approved = group.takes(&founder)(START + 1, approve(&second));
    let before = group.record.to_bytes();
    let taken = group
        .record
        .take(vec![approved.clone(), approved, group.founded.clone()]);
    assert_eq!(taken, []);
    assert_eq!(group.record.to_bytes(), before);
}

fn of_a_busy_organisation() -> (Group, Vec<Statement>) {
    let founder = Device::new(1, "집 맥북");
    let others = (2..9)
        .map(|number| Device::new(number, "회사 맥"))
        .collect::<Vec<_>>();
    let mut group = Group::organisation(&founder);
    let first = group.takes(&founder)(START + 1, approve_as_administrator(&others[0]));
    group.takes(&others[0])(START + 2, approve(&others[1]));
    let kept = group.takes(&others[0])(START + 3, approve(&others[2]));
    group.takes(&others[0])(START + 4, make_administrator(&others[2]));
    group.takes(&others[2])(START + 5, approve_as_administrator(&others[3]));
    group.takes(&others[3])(START + 6, approve(&others[4]));
    group.takes(&founder)(START + 7, renew(&[&others[1], &others[4]]));
    group.takes(&founder)(START + 8, approve(&others[1]));
    group.takes(&others[4])(START + 9, remove(&others[4]));
    group.takes(&founder)(START + 10, approve(&others[5]));
    group.takes(&founder)(
        START + 11,
        remove_and_keep(&others[0], &[kept.identity(), first.identity()]),
    );
    group.takes(&others[3])(START + 12, approve(&others[6]));
    let statements = group.record.to_give();
    (group, statements)
}

#[test]
fn the_same_statements_give_the_same_members_in_whatever_order_and_however_often() {
    let (group, statements) = of_a_busy_organisation();
    let expected = group.members();
    let founder = Device::new(1, "집 맥북").id();
    let approved = [4, 3, 7].map(|number| Device::new(number, "회사 맥").id());
    assert_eq!(expected, [vec![founder], approved.to_vec()].concat());

    let reversed = statements.iter().rev().cloned().collect::<Vec<_>>();
    assert_eq!(
        members_of(&Record::of(reversed).unwrap(), START + DAY),
        expected
    );

    for seed in 1..=16 {
        let mut shuffler = Shuffler { state: seed };
        let mut arriving = statements.clone();
        arriving.extend(statements.iter().take(4).cloned());
        shuffler.shuffle(&mut arriving);
        let mut one_by_one = Record::founded_by(group.founded.clone()).unwrap();
        for statement in arriving {
            one_by_one.take(vec![statement]);
        }
        assert_eq!(
            one_by_one.members_at(START + DAY),
            group.record.members_at(START + DAY)
        );
        assert_eq!(
            one_by_one.to_bytes(),
            group.record.to_bytes(),
            "seed {seed}"
        );
    }
}

#[test]
fn a_device_that_got_the_statements_months_later_has_the_same_members_and_none_that_was_only_named()
{
    let (founder, early, late, new, named) = (
        Device::new(1, "집 맥북"),
        Device::new(2, "회사 맥"),
        Device::new(3, "맥 미니"),
        Device::new(4, "지수의 맥"),
        Device::new(5, "낯선 맥"),
    );
    let mut group = Group::organisation(&founder);
    group.takes(&founder)(START + 1, approve(&early));
    group.takes(&founder)(START + 2, approve(&late));
    let mut at_the_early_one = holds_a_group(&early, &group);
    let mut at_the_late_one = holds_a_group(&late, &group);
    let approval = group.takes(&founder)(START + DAY, approve(&new));
    at_the_early_one.take(vec![approval.clone()], START + DAY);
    at_the_late_one.take(vec![approval], START + 80 * DAY);
    let naming = named.states(group.id)(START + 80 * DAY, approve(&named));
    at_the_late_one.take(vec![naming], START + 80 * DAY);

    for (now, has_the_new_one) in [(START + 89 * DAY, true), (START + 92 * DAY, false)] {
        let [members, of_the_late_one] = [&at_the_early_one, &at_the_late_one]
            .map(|trust| members_of(trust.record(GroupKind::Organisation).unwrap(), now));
        assert_eq!(members, of_the_late_one);
        assert_eq!(members.contains(&new.id()), has_the_new_one);
        assert!(!members.contains(&named.id()));
    }
}

#[test]
fn an_administrator_or_the_member_itself_removes_in_an_organisation() {
    let founder = Device::new(1, "집 맥북");
    let (member, other) = (Device::new(2, "회사 맥"), Device::new(3, "맥 미니"));
    let mut group = Group::organisation(&founder);
    group.takes(&founder)(START + 1, approve(&member));
    group.takes(&founder)(START + 2, approve(&other));

    group.takes(&member)(START + 3, remove(&other));
    assert_eq!(group.members(), ids(&[&founder, &member, &other]));
    group.takes(&member)(START + 4, remove(&member));
    assert_eq!(group.members(), ids(&[&founder, &other]));
    group.takes(&founder)(START + 5, remove(&other));
    assert_eq!(group.members(), ids(&[&founder]));
}
