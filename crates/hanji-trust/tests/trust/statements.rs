#![cfg(test)]

use crate::world::{
    DAY, Device, Group, START, approve, approve_as_administrator, make_administrator, members_of,
    number, of_a_later_version, remove, remove_and_keep, renew, sign,
};
use hanji_trust::bytes::{Unreadable, with_its_length};
use hanji_trust::{
    Body, GroupId, GroupKind, MOST_BYTES_OF_A_STATEMENT, NewerVersion, Purpose, Record, Statement,
    StatementId, UnknownKind, bytes_of_statements, digest_for, packed, statements_in,
};

fn signed_of_a_length(signer: &Device, group: GroupId, length: usize) -> Vec<u8> {
    let bytes_around_the_content = 154;
    let body = Body::Unknown(UnknownKind {
        kind: 99,
        may_go_on_without_it: true,
        content: vec![7; length - bytes_around_the_content],
    });
    let text = signer.draft(group)(START, body).text().unwrap();
    let signature = signer.signs_with_the_approval_key(&text);
    let unsigned = &text[text.len() + signature.bytes().len() - length..];
    [unsigned, signature.bytes()].concat()
}

#[test]
fn a_statement_of_each_kind_is_read_as_it_was_written() {
    let (founder, other) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let group = Group::organisation(&founder);
    let bodies = [
        approve(&other),
        approve_as_administrator(&other),
        make_administrator(&other),
        renew(&[&founder, &other]),
        remove(&other),
        remove_and_keep(&other, &[StatementId::from_bytes([9; 32]); 3]),
        of_a_later_version(true),
        of_a_later_version(false),
    ];
    for body in bodies {
        let statement = founder.states(group.id)(START + 5, body.clone());
        let read = Statement::read(&statement.to_bytes()).unwrap();
        assert_eq!(read, statement);
        assert_eq!(read.body(), &body);
        assert_eq!(read.group(), group.id);
        assert_eq!(read.signer(), founder.id());
        assert_eq!(read.signed_at(), START + 5);
        assert_eq!(read.number(), number(1));
        assert!(read.is_signed_by(founder.card.keys().approval()));
    }
}

#[test]
fn the_identity_of_a_group_is_the_digest_of_its_founding() {
    let founder = Device::new(1, "집 맥북");
    for kind in [GroupKind::Personal, GroupKind::Organisation] {
        let name = match kind {
            GroupKind::Personal => "",
            GroupKind::Organisation => "플랜드",
        };
        let statement = founder.founds(kind, name);
        let bytes = statement.to_bytes();
        let signed = &bytes[..bytes.len() - 64];
        assert_eq!(
            statement.group().bytes(),
            &digest_for(Purpose::Statement, signed)
        );
        assert_eq!(statement.identity().bytes(), statement.group().bytes());
    }
}

#[test]
fn a_statement_with_a_changed_byte_changes_no_record() {
    let (founder, new) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let mut group = Group::personal(&founder);
    let bytes = founder.states(group.id)(START + 1, approve(&new)).to_bytes();
    let changed = (0..bytes.len()).filter_map(|place| {
        let mut changed = bytes.clone();
        changed[place] ^= 1;
        Statement::read(&changed).ok()
    });
    let taken = group.record.take(changed.collect());
    assert_eq!(taken, Vec::new());
    assert_eq!(group.members(), [founder.id()]);
    assert_eq!(
        group.record.to_bytes(),
        Group::personal(&founder).record.to_bytes()
    );
}

#[test]
fn a_statement_that_fails_a_check_changes_no_record() {
    let founder = Device::new(1, "집 맥북");
    let (member, stranger, new) = (
        Device::new(2, "회사 맥"),
        Device::new(3, "낯선 맥"),
        Device::new(4, "새 맥"),
    );
    let mut group = Group::organisation(&founder);
    let elsewhere = Group::personal(&founder);
    group.takes(&founder)(START + 1, approve(&member));
    let before = group.record.to_bytes();

    let by_the_device_key = {
        let draft = founder.draft(group.id)(START + 2, approve(&new));
        let signature = founder.signs_with_the_device_key(&draft.text().unwrap());
        draft.signed_with(&signature).unwrap()
    };
    let refused = [
        founder.states(elsewhere.id)(START + 2, approve(&new)),
        stranger.states(group.id)(START + 2, approve(&new)),
        by_the_device_key,
        member.states(group.id)(START + 2, approve(&new)),
    ];
    for statement in refused {
        assert_eq!(group.record.take(vec![statement]), Vec::new());
        assert_eq!(group.record.to_bytes(), before);
        assert_eq!(group.members(), [founder.id(), member.id()]);
    }
}

#[test]
fn a_statement_that_is_dropped_neither_waits_nor_is_given_on() {
    let (founder, member, new) = (
        Device::new(1, "집 맥북"),
        Device::new(2, "회사 맥"),
        Device::new(3, "새 맥"),
    );
    let mut group = Group::personal(&founder);
    let elsewhere = Group::personal(&member);
    group.takes(&founder)(START + 1, approve(&member));
    let before = group.record.to_give();

    let with_a_changed_signature = {
        let mut bytes = member.states(group.id)(START + 2, approve(&new)).to_bytes();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        bytes
    };
    let by_the_device_key = {
        let draft = member.draft(group.id)(START + 2, approve(&new));
        let signature = member.signs_with_the_device_key(&draft.text().unwrap());
        draft.signed_with(&signature).unwrap().to_bytes()
    };
    for dropped in [
        with_a_changed_signature,
        member.states(elsewhere.id)(START + 2, approve(&new)).to_bytes(),
        by_the_device_key,
        signed_of_a_length(&member, group.id, MOST_BYTES_OF_A_STATEMENT + 1),
    ] {
        let received = with_its_length(&dropped).unwrap();
        group.record.take(statements_in(&received));
        assert_eq!(group.record.count_of_waiting(), 0);
        assert_eq!(group.record.to_give(), before);
    }

    let longest = signed_of_a_length(&member, group.id, MOST_BYTES_OF_A_STATEMENT);
    let received = with_its_length(&longest).unwrap();
    assert_eq!(group.record.take(statements_in(&received)).len(), 1);
}

#[test]
fn a_statement_has_at_most_4_kib() {
    let founder = Device::new(1, "집 맥북");
    let group = Group::personal(&founder);
    let of_a_length = |length| Statement::read(&signed_of_a_length(&founder, group.id, length));
    let longest = of_a_length(MOST_BYTES_OF_A_STATEMENT).unwrap();
    assert_eq!(longest.to_bytes().len(), 4_096);
    assert!(matches!(
        of_a_length(MOST_BYTES_OF_A_STATEMENT + 1),
        Err(Unreadable::TooLong)
    ));
}

#[test]
fn a_set_of_statements_is_read_as_it_was_written_and_goes_on_after_a_part_that_is_none() {
    let (founder, other) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let group = Group::personal(&founder);
    let approved = founder.states(group.id)(START + 1, approve(&other));
    let both = [group.founded.clone(), approved.clone()];
    assert_eq!(statements_in(&bytes_of_statements(&both)), both);

    let around_a_part_that_is_none = [
        bytes_of_statements(&both[..1]),
        vec![0, 3, 1, 2, 3],
        bytes_of_statements(&both[1..]),
    ]
    .concat();
    assert_eq!(statements_in(&around_a_part_that_is_none), both);

    let cut_short = bytes_of_statements(&both);
    assert_eq!(
        statements_in(&cut_short[..cut_short.len() - 1]),
        both[..1].to_vec()
    );
}

#[test]
fn statements_are_packed_in_order_into_parts_below_a_bound() {
    let founder = Device::new(1, "집 맥북");
    let group = Group::personal(&founder);
    let statements = (0..5)
        .map(|time| founder.states(group.id)(START + time, of_a_later_version(true)))
        .collect::<Vec<_>>();
    let length = statements[0].to_bytes().len() + 2;
    let packs = packed(&statements, 2 * length);
    let lengths = packs.iter().map(Vec::len).collect::<Vec<_>>();
    assert_eq!(lengths, [2 * length, 2 * length, length]);
    assert_eq!(statements_in(&packs.concat()), statements);
    assert_eq!(packed(&statements, 1).len(), 5);
    assert_eq!(packed(&[], 1), Vec::<Vec<u8>>::new());
}

#[test]
fn a_statement_of_an_unknown_kind_says_that_a_newer_version_is_there_or_needed() {
    let (founder, stranger) = (Device::new(1, "집 맥북"), Device::new(2, "낯선 맥"));
    let mut group = Group::personal(&founder);
    let before = group.record.statements().to_vec();

    let made_up = {
        let draft = founder.draft(group.id)(START + 1, of_a_later_version(false));
        let text = draft.text().unwrap();
        draft.signed_with(&stranger.signs_with_the_approval_key(&text))
    };
    group.record.take(vec![made_up.unwrap()]);
    group.takes(&stranger)(START + 1, of_a_later_version(false));
    assert_eq!(group.record.newer_version(), NewerVersion::NotNeeded);

    group.takes(&founder)(START + 2, of_a_later_version(true));
    assert_eq!(group.record.newer_version(), NewerVersion::Offered);
    group.takes(&founder)(START + 3, of_a_later_version(false));
    assert_eq!(group.record.newer_version(), NewerVersion::NeededToGoOn);

    assert_eq!(group.record.statements(), before);
    assert_eq!(group.members(), [founder.id()]);
    let read_again = Record::read(&group.record.to_bytes()).unwrap();
    assert_eq!(read_again.newer_version(), NewerVersion::NeededToGoOn);
}

#[test]
fn a_known_kind_with_the_mark_of_another_kind_is_no_statement() {
    let founder = Device::new(1, "집 맥북");
    let group = Group::personal(&founder);
    for body in [approve(&founder), remove(&founder)] {
        let mut bytes = founder.states(group.id)(START, body).to_bytes();
        bytes[1] ^= 1;
        assert!(matches!(
            Statement::read(&bytes),
            Err(Unreadable::NotAValue(_))
        ));
    }
}

#[test]
fn a_renewal_names_one_to_sixty_four_devices() {
    let founder = Device::new(1, "집 맥북");
    let group = Group::organisation(&founder);
    let of_a_count = |count| {
        let draft = founder.draft(group.id)(START, Body::Renew(vec![founder.id(); count]));
        draft.signed_with(&sign(
            &p256::ecdsa::SigningKey::from_slice(&[1; 32]).unwrap(),
            b"",
        ))
    };
    assert!(of_a_count(1).is_ok());
    assert!(of_a_count(64).is_ok());
    for count in [0, 65] {
        assert!(matches!(
            of_a_count(count),
            Err(Unreadable::CountOutOfBounds)
        ));
    }
}

#[test]
fn a_record_begins_with_a_founding_that_its_founder_signed() {
    let (founder, other) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let group = Group::personal(&founder);
    let approved = founder.states(group.id)(START + 1, approve(&other));
    assert!(Record::of(vec![approved.clone()]).is_err());
    assert!(Record::read(&[]).is_err());

    let mut bytes = group.founded.to_bytes();
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    let not_signed = Statement::read(&bytes).unwrap();
    assert!(Record::founded_by(not_signed).is_err());

    let record = Record::of(vec![approved, group.founded]).unwrap();
    assert_eq!(members_of(&record, START + DAY), [founder.id(), other.id()]);
}
