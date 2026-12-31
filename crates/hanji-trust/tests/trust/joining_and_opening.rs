#![cfg(test)]

use crate::world::{DAY, Device, Group, START, approve, at, holds_a_group, joins, number};
use hanji_trust::{
    Act, Answer, Files, GroupKind, Narrowing, Record, Refusal, SignedAct, Trust, Way, Widening,
};

const NOW: u64 = START + DAY;

struct Invited {
    own: Device,
    approving: Device,
    personal: Group,
    organization: Group,
}

fn invited() -> Invited {
    let (own, approving) = (Device::new(1, "집 PC"), Device::new(2, "회사 맥"));
    let mut personal = Group::personal(&approving);
    let mut organization = Group::organization(&approving);
    for group in [&mut personal, &mut organization] {
        group.takes(&approving)(START + 1, approve(&own));
    }
    Invited {
        own,
        approving,
        personal,
        organization,
    }
}

fn joining_and_opening(own: &Device, group: &Group) -> Act {
    own.acts(Widening::JoinAndTurnOn(group.record.to_bytes()), number(1))
}

fn joined_and_open(invited: &Invited) -> Trust {
    Trust::of_a_new_device(*invited.own.card.keys())
        .after(
            &joining_and_opening(&invited.own, &invited.personal),
            at(NOW),
        )
        .unwrap()
}

fn restored(own: &Device, files: &Files) -> Trust {
    Trust::restored(*own.card.keys(), files).unwrap()
}

#[test]
fn one_act_joins_a_personal_group_and_opens_the_computer_to_it() {
    let invited = invited();
    let trust = joined_and_open(&invited);
    let way = Way {
        group: invited.personal.id,
        device: invited.approving.id(),
    };
    assert_eq!(trust.answer_to(way, NOW), Answer::Open);
}

#[test]
fn a_computer_that_was_open_in_its_organization_stays_open() {
    let invited = invited();
    let trust = joins(
        &joined_and_open(&invited),
        &invited.own,
        &invited.organization,
    );
    assert!(trust.list().is_open_to_others());
}

#[test]
fn the_computer_is_open_after_the_files_were_read_again_until_its_person_turned_it_off() {
    let invited = invited();
    let trust = joined_and_open(&invited);
    let again = restored(&invited.own, &trust.files());
    assert!(again.list().is_open_to_others());

    let off = trust
        .after(&Act::Narrow(Narrowing::TurnOff), at(NOW))
        .unwrap();
    let written_back = Files {
        list: [off.files().list, trust.files().list].concat(),
        ..off.files()
    };
    for files in [off.files(), written_back] {
        assert!(!restored(&invited.own, &files).list().is_open_to_others());
    }
}

#[test]
fn an_opening_that_another_program_changed_in_the_files_does_not_count() {
    let invited = invited();
    let files = joined_and_open(&invited).files();
    for place in 0..files.list.len() {
        let mut changed = files.clone();
        changed.list[place] ^= 1;
        assert!(
            !restored(&invited.own, &changed).list().is_open_to_others(),
            "the byte {place}"
        );
    }
}

#[test]
fn a_record_that_is_refused_opens_nothing() {
    let invited = invited();
    let new = Trust::of_a_new_device(*invited.own.card.keys());
    let of_others = Group::personal(&invited.approving);
    for group in [&of_others, &invited.organization] {
        let act = joining_and_opening(&invited.own, group);
        assert_eq!(
            new.after(&act, at(NOW)).err(),
            Some(Refusal::RecordNotValid)
        );
    }

    let own_group = Group::personal(&invited.own);
    let in_a_group = holds_a_group(&invited.own, &own_group);
    let act = joining_and_opening(&invited.own, &invited.personal);
    assert_eq!(
        in_a_group.after(&act, at(NOW)).err(),
        Some(Refusal::AlreadyInAGroup)
    );
    assert_eq!(
        in_a_group.record(GroupKind::Personal).map(Record::group),
        Some(own_group.id)
    );
}

#[test]
fn the_signature_of_a_joining_alone_does_not_open_the_computer() {
    let invited = invited();
    let record = invited.personal.record.to_bytes();
    let Act::Widen(joining) = invited.own.acts(Widening::Join(record.clone()), number(1)) else {
        panic!("a joining is no signed act");
    };
    let changed = Act::Widen(SignedAct {
        widening: Widening::JoinAndTurnOn(record),
        ..joining
    });
    assert_eq!(
        Trust::of_a_new_device(*invited.own.card.keys())
            .after(&changed, at(NOW))
            .err(),
        Some(Refusal::NotSigned)
    );
}
