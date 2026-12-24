#![cfg(test)]

use crate::world::{
    DAY, Device, Group, START, approve, at, holds_a_group, ids, joins, lets_in, number, states,
    turns_it_on,
};
use hanji_trust::{
    Act, Answer, Files, GroupKind, NotARecord, Record, Refusal, Trust, Way, Widening,
};

fn trust_of(own: &Device) -> Trust {
    Trust::of_a_new_device(*own.card.keys())
}

fn joining(own: &Device, record: &[u8]) -> Act {
    own.acts(Widening::Join(record.to_vec()), number(2))
}

#[test]
fn a_device_founds_one_group_of_each_kind() {
    let own = Device::new(1, "집 맥북");
    let (personal, organisation) = (
        own.founds(GroupKind::Personal, ""),
        own.founds(GroupKind::Organisation, "플랜드"),
    );
    let trust = trust_of(&own)
        .after(&states(&personal), at(START))
        .unwrap()
        .after(&states(&organisation), at(START))
        .unwrap();
    for (kind, founded) in [
        (GroupKind::Personal, personal),
        (GroupKind::Organisation, organisation),
    ] {
        assert_eq!(trust.record(kind).unwrap().group(), founded.group());
        assert!(trust.record_of(founded.group()).is_some());
        assert_eq!(
            trust.after(&states(&founded), at(START)).err(),
            Some(Refusal::AlreadyInAGroup)
        );
    }
}

#[test]
fn no_record_begins_with_an_organisation_that_has_no_name() {
    let nameless = Device::new(1, "집 맥북").founds(GroupKind::Organisation, "");
    assert!(matches!(
        Record::of(vec![nameless]),
        Err(NotARecord::NothingFoundsIt)
    ));
}

#[test]
fn a_member_of_a_group_joins_one_of_the_other_kind_and_none_of_the_same() {
    let (own, other) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let first = Group::personal(&own);
    let mut second = Group::personal(&other);
    second.takes(&other)(START + 1, approve(&own));
    let mut organisation = Group::organisation(&other);
    organisation.takes(&other)(START + 1, approve(&own));

    let trust = holds_a_group(&own, &first);
    assert_eq!(
        trust
            .after(&joining(&own, &second.record.to_bytes()), at(START + DAY))
            .err(),
        Some(Refusal::AlreadyInAGroup)
    );
    assert_eq!(
        trust.record(GroupKind::Personal).map(Record::group),
        Some(first.id)
    );
    let in_both = joins(&trust, &own, &organisation);
    assert_eq!(
        in_both.record(GroupKind::Personal).map(Record::group),
        Some(first.id)
    );
    assert_eq!(
        in_both.record(GroupKind::Organisation).map(Record::group),
        Some(organisation.id)
    );
}

#[test]
fn a_record_that_does_not_found_its_group_or_admit_this_device_is_not_joined() {
    let (own, other) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let group = Group::personal(&other);
    let approved = other.states(group.id)(START + 1, approve(&own));
    let without_a_founding = hanji_trust::bytes_of_statements(std::slice::from_ref(&approved));
    let without_this_device = group.record.to_bytes();
    for record in [without_a_founding, without_this_device, Vec::new()] {
        assert_eq!(
            trust_of(&own)
                .after(&joining(&own, &record), at(START + DAY))
                .err(),
            Some(Refusal::RecordNotValid)
        );
    }
}

#[test]
fn a_device_keeps_its_group_when_statements_of_another_one_come() {
    let (own, other) = (Device::new(1, "집 맥북"), Device::new(2, "낯선 맥"));
    let group = Group::personal(&own);
    let mut stranger = Group::personal(&other);
    stranger.takes(&other)(START + 1, approve(&own));
    let mut trust = holds_a_group(&own, &group);
    let before = trust.files();
    assert_eq!(trust.take(stranger.record.to_give(), START + DAY), []);
    assert_eq!(trust.files(), before);
}

#[test]
fn statements_reach_the_record_of_their_group() {
    let own = Device::new(1, "집 맥북");
    let (of_the_person, of_the_company) = (Device::new(2, "맥 미니"), Device::new(3, "회사 맥"));
    let (personal, organisation) = (Group::personal(&own), Group::organisation(&own));
    let mut trust = joins(&holds_a_group(&own, &personal), &own, &organisation);
    let arriving = [
        own.states(organisation.id)(START + 1, approve(&of_the_company)),
        own.states(personal.id)(START + 1, approve(&of_the_person)),
    ];
    let taken = trust.take(arriving.to_vec(), START + DAY);
    assert_eq!(taken.len(), 2);
    let card_of = |group, device: &Device| {
        let way = Way {
            group,
            device: device.id(),
        };
        trust.card_on(way).cloned()
    };
    assert_eq!(
        card_of(personal.id, &of_the_person),
        Some(of_the_person.card.clone())
    );
    assert_eq!(
        card_of(organisation.id, &of_the_company),
        Some(of_the_company.card.clone())
    );
    assert_eq!(card_of(personal.id, &of_the_company), None);
}

#[test]
fn joining_a_personal_group_turns_the_opening_off_and_joining_an_organisation_does_not() {
    let (own, other) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let (mut personal, mut organisation) = (Group::personal(&other), Group::organisation(&other));
    personal.takes(&other)(START + 1, approve(&own));
    organisation.takes(&other)(START + 1, approve(&own));
    let way = Way {
        group: personal.id,
        device: other.id(),
    };

    let open = turns_it_on(&holds_a_group(&own, &organisation), &own);
    let joined = joins(&open, &own, &personal);
    assert!(!joined.list().is_open_to_others());
    assert_eq!(joined.answer_to(way, START + DAY), Answer::Nothing);

    let open = turns_it_on(&holds_a_group(&own, &personal), &own);
    let joined = joins(&open, &own, &organisation);
    assert!(joined.list().is_open_to_others());
    assert_eq!(joined.answer_to(way, START + DAY), Answer::Open);
}

#[test]
fn trust_is_restored_from_its_files() {
    let (own, other) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let personal = Group::personal(&own);
    let mut organisation = Group::organisation(&own);
    organisation.takes(&own)(START + 1, approve(&other));
    let trust = joins(&holds_a_group(&own, &personal), &own, &organisation);
    let trust = lets_in(&turns_it_on(&trust, &own), &own, &other);

    let restored = Trust::restored(*own.card.keys(), &trust.files()).unwrap();
    assert_eq!(restored.files(), trust.files());
    assert_eq!(restored.own_identity(), own.id());
    assert!(restored.list().is_open_to_others());
    assert_eq!(restored.list().devices(), ids(&[&other]));

    let exchanged = Files {
        personal: trust.files().organisation,
        ..trust.files()
    };
    assert_eq!(
        Trust::restored(*own.card.keys(), &exchanged).err(),
        Some(NotARecord::OfTheOtherKind)
    );
}
