#![cfg(test)]

use crate::world::{
    DAY, Device, Group, START, approve, approve_as_administrator, ids, make_administrator, remove,
    renew,
};
use hanji_trust::{EntryOfARemoval, Removal, Trusted};

#[test]
fn the_screen_shows_a_device_that_was_let_in_with_its_time_and_those_that_go_with_it() {
    let (founder, removed) = (Device::new(1, "맥 미니"), Device::new(2, "잃은 맥"));
    let (first, below) = (Device::new(3, "회사 맥"), Device::new(4, "집 맥북"));
    let mut group = Group::personal(&founder);
    group.takes(&founder)(START + 1, approve(&removed));
    let approved = group.takes(&removed)(START + 2, approve(&first));
    group.takes(&first)(START + 3, approve(&below));
    assert_eq!(
        group.record.entries_of_a_removal(removed.id(), START + DAY),
        [EntryOfARemoval {
            statement: approved.identity(),
            signed_at: START + 2,
            trusted: Trusted::LetIn {
                device: first.id(),
                as_administrator: false,
            },
            goes_with_it: vec![below.id()],
        }]
    );

    let without_a_mark = Removal {
        device: removed.id(),
        kept: Vec::new(),
    };
    assert_eq!(
        group.record.members_after(&without_a_mark, START + DAY),
        [founder.id()]
    );
    let with_a_mark = Removal {
        device: removed.id(),
        kept: vec![approved.identity()],
    };
    assert_eq!(
        group.record.members_after(&with_a_mark, START + DAY),
        ids(&[&founder, &first, &below])
    );
}

#[test]
fn the_screen_shows_each_device_that_was_let_in() {
    let (founder, removed) = (Device::new(1, "맥 미니"), Device::new(2, "잃은 맥"));
    let (first, second, gone) = (
        Device::new(3, "회사 맥"),
        Device::new(4, "집 맥북"),
        Device::new(5, "헌 맥"),
    );
    let mut group = Group::personal(&founder);
    group.takes(&founder)(START + 1, approve(&removed));
    group.takes(&removed)(START + 2, approve(&first));
    group.takes(&removed)(START + 3, approve(&second));
    group.takes(&removed)(START + 4, approve(&gone));
    group.takes(&founder)(START + 5, remove(&gone));
    let let_in = group
        .record
        .entries_of_a_removal(removed.id(), START + DAY)
        .into_iter()
        .map(|entry| (entry.trusted, entry.goes_with_it))
        .collect::<Vec<_>>();
    let entry_of = |device: &Device| {
        let trusted = Trusted::LetIn {
            device: device.id(),
            as_administrator: false,
        };
        (trusted, Vec::new())
    };
    assert_eq!(let_in, [entry_of(&first), entry_of(&second)]);
}

#[test]
fn the_screen_shows_the_renewals_and_the_administrators_of_a_removed_administrator() {
    let (founder, removed) = (Device::new(1, "맥 미니"), Device::new(2, "관리자 맥"));
    let (renewed, made) = (Device::new(3, "회사 맥"), Device::new(4, "집 맥북"));
    let mut group = Group::organisation(&founder);
    group.takes(&founder)(START + 1, approve_as_administrator(&removed));
    group.takes(&founder)(START + 2, approve(&renewed));
    group.takes(&founder)(START + 3, approve(&made));
    group.takes(&removed)(START + 4, renew(&[&renewed]));
    group.takes(&removed)(START + 5, make_administrator(&made));
    let entries = group
        .record
        .entries_of_a_removal(removed.id(), START + DAY)
        .into_iter()
        .map(|entry| (entry.signed_at, entry.trusted))
        .collect::<Vec<_>>();
    assert_eq!(
        entries,
        [
            (START + 4, Trusted::Renewed(vec![renewed.id()])),
            (START + 5, Trusted::MadeAdministrator(made.id())),
        ]
    );
}
