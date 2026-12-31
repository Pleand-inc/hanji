#![cfg(test)]

use crate::world::{
    DAY, Device, Group, START, approve, at, holds_a_group, joins, lets_in, make_administrator,
    number, of_a_later_version, remove, renew, states, turns_it_on,
};
use hanji_trust::{
    Act, Body, GroupKind, Moment, Narrowing, Refusal, SignedAct, Statement, Trust, Widening,
};

const WITH_A_NUMBER_THAT_WAS_TAKEN: Moment = Moment {
    now: START + DAY,
    number_is_valid: false,
};

fn refusal(trust: &Trust, act: &Act) -> Option<Refusal> {
    trust.after(act, at(START + DAY)).err()
}

struct Office {
    own: Device,
    member: Device,
    group: Group,
    trust: Trust,
}

fn office() -> Office {
    let (own, member) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let mut group = Group::organization(&own);
    group.takes(&own)(START + 1, approve(&member));
    let trust = holds_a_group(&own, &group);
    Office {
        own,
        member,
        group,
        trust,
    }
}

#[test]
fn an_act_is_read_as_it_was_written() {
    let own = Device::new(1, "집 맥북");
    let other = Device::new(2, "회사 맥").id();
    let acts = [
        states(&own.founds(GroupKind::Personal, "")),
        own.acts(Widening::Join(b"the bytes of a record".to_vec()), number(1)),
        own.acts(
            Widening::JoinAndTurnOn(b"the bytes of a record".to_vec()),
            number(1),
        ),
        own.acts(Widening::LetIn(other), number(1)),
        own.acts(Widening::TurnOn, number(1)),
        Act::Narrow(Narrowing::TurnOff),
        Act::Narrow(Narrowing::TakeOff(other)),
        Act::Narrow(Narrowing::EndChannel(other)),
    ];
    for act in acts {
        assert_eq!(Act::read(&act.to_bytes()).unwrap(), act);
        let has_a_number = !matches!(act, Act::Narrow(_));
        assert_eq!(act.number().is_some(), has_a_number);
    }
}

#[test]
fn a_signed_act_without_a_number_is_no_act() {
    let own = Device::new(1, "집 맥북");
    let act = own.acts(Widening::TurnOn, number(1)).to_bytes();
    let without_a_number = [&act[..1], &act[17..]].concat();
    assert!(Act::read(&without_a_number).is_err());
}

#[test]
fn a_signature_covers_the_act_and_its_number_and_is_of_the_key_of_this_computer() {
    let Office {
        own, member, trust, ..
    } = office();
    let let_in = Widening::LetIn(member.id());
    let signature = own.signs_with_the_approval_key(&let_in.text(number(1)));
    let with = |widening: Widening, which: u8, signature| {
        Act::Widen(SignedAct {
            widening,
            number: number(which),
            signature,
        })
    };
    assert_eq!(refusal(&trust, &with(let_in.clone(), 1, signature)), None);

    let by_the_device_key = own.signs_with_the_device_key(&let_in.text(number(1)));
    let by_another_member = member.signs_with_the_approval_key(&let_in.text(number(1)));
    let changed = [
        with(let_in.clone(), 2, signature),
        with(Widening::LetIn(own.id()), 1, signature),
        with(Widening::TurnOn, 1, signature),
        with(let_in.clone(), 1, by_the_device_key),
        with(let_in, 1, by_another_member),
    ];
    for act in changed {
        assert_eq!(refusal(&trust, &act), Some(Refusal::NotSigned), "{act:?}");
    }
}

#[test]
fn a_statement_that_this_computer_did_not_sign_is_no_act_of_it() {
    let Office {
        member,
        group,
        trust,
        ..
    } = office();
    let removal = member.states(group.id)(START + 2, remove(&member));
    assert_eq!(refusal(&trust, &states(&removal)), Some(Refusal::NotSigned));
}

#[test]
fn an_act_that_was_taken_before_does_not_open_the_computer_again() {
    let Office { own, trust, .. } = office();
    let turning_on = own.acts(Widening::TurnOn, number(4));
    let off = turns_it_on(&trust, &own)
        .after(&Act::Narrow(Narrowing::TurnOff), at(START + DAY))
        .unwrap();
    assert!(!off.list().is_open_to_others());
    assert_eq!(
        off.after(&turning_on, WITH_A_NUMBER_THAT_WAS_TAKEN).err(),
        Some(Refusal::NumberNotValid)
    );
}

#[test]
fn a_statement_reaches_another_member_with_the_number_of_the_first_holder() {
    let Office {
        own,
        member,
        group,
        trust,
    } = office();
    let new = Device::new(3, "맥 미니");
    let mut draft = own.draft(group.id)(START + 2, approve(&new));
    draft.number = number(77);
    let statement = own.signs(&draft);
    let after = trust.after(&states(&statement), at(START + 2)).unwrap();
    let given = after.record(GroupKind::Organization).unwrap().to_give();

    let mut at_the_member = holds_a_group(&member, &group);
    let taken = at_the_member.take(given, START + 2 * DAY);
    assert_eq!(taken, [statement.identity()]);
    let record = at_the_member.record(GroupKind::Organization).unwrap();
    let held = record.statements().last().unwrap();
    assert_eq!(held.number(), number(77));
    assert!(held.is_signed_by(own.card.keys().approval()));
}

#[test]
fn a_member_that_is_no_administrator_signs_no_approval() {
    let Office { member, group, .. } = office();
    let trust = holds_a_group(&member, &group);
    let approval = member.states(group.id)(START + 2, approve(&Device::new(3, "맥 미니")));
    assert_eq!(
        refusal(&trust, &states(&approval)),
        Some(Refusal::NotAllowedToSign)
    );
    assert_eq!(
        trust
            .after(&states(&approval), WITH_A_NUMBER_THAT_WAS_TAKEN)
            .err(),
        Some(Refusal::NumberNotValid)
    );
}

#[test]
fn a_statement_of_no_group_of_this_device_or_of_an_unknown_kind_is_not_signed_here() {
    let Office {
        own, group, trust, ..
    } = office();
    let elsewhere = Group::personal(&own);
    for (group, body) in [
        (elsewhere.id, approve(&Device::new(3, "맥 미니"))),
        (group.id, of_a_later_version(true)),
    ] {
        let statement = own.states(group)(START + 2, body);
        assert_eq!(
            refusal(&trust, &states(&statement)),
            Some(Refusal::NotAllowedToSign)
        );
    }
}

#[test]
fn a_signature_that_does_not_hold_is_told_before_a_number_that_was_taken() {
    let Office { member, trust, .. } = office();
    let act = member.acts(Widening::TurnOn, number(1));
    assert_eq!(
        trust.after(&act, WITH_A_NUMBER_THAT_WAS_TAKEN).err(),
        Some(Refusal::NotSigned)
    );
}

#[test]
fn a_device_whose_removal_arrived_is_not_let_in() {
    let Office {
        own,
        member,
        group,
        mut trust,
    } = office();
    let act = own.acts(Widening::LetIn(member.id()), number(5));
    assert_eq!(refusal(&trust, &act), None);
    let removal = own.states(group.id)(START + 2, remove(&member));
    trust.take(vec![removal], START + DAY);
    assert_eq!(refusal(&trust, &act), Some(Refusal::NotAMember));
    assert_eq!(trust.list().devices(), []);
}

#[test]
fn a_statement_about_a_stranger_or_a_removed_device_is_refused_with_its_reason() {
    let Office {
        own,
        member,
        group,
        mut trust,
    } = office();
    trust.take(
        vec![own.states(group.id)(START + 2, remove(&member))],
        START + DAY,
    );
    let stranger = Device::new(9, "낯선 맥");
    for (device, reason) in [
        (stranger, Refusal::NotAMember),
        (member, Refusal::DeviceWasRemoved),
    ] {
        for body in [
            make_administrator(&device),
            renew(&[&own, &device]),
            remove(&device),
        ] {
            let statement = own.states(group.id)(START + 3, body);
            assert_eq!(refusal(&trust, &states(&statement)), Some(reason));
        }
    }
}

#[test]
fn a_name_outside_the_bounds_is_neither_approved_nor_founded() {
    let Office {
        own, group, trust, ..
    } = office();
    let too_long = "가".repeat(65);
    for name in [too_long.as_str(), " \n", "\u{202E}"] {
        let approval = own.states(group.id)(START + 2, approve(&Device::new(3, name)));
        assert_eq!(
            refusal(&trust, &states(&approval)),
            Some(Refusal::NameNotAllowed)
        );
    }
    for name in ["", too_long.as_str(), " \n", "\u{202E}"] {
        let new = Trust::of_a_new_device(*own.card.keys());
        let founding = own.founds(GroupKind::Organization, name);
        assert_eq!(
            refusal(&new, &states(&founding)),
            Some(Refusal::NameNotAllowed)
        );
    }
    let nameless = Device::new(4, " ");
    let new = Trust::of_a_new_device(*nameless.card.keys());
    let founding = nameless.founds(GroupKind::Personal, "");
    assert_eq!(
        refusal(&new, &states(&founding)),
        Some(Refusal::NameNotAllowed)
    );
}

#[test]
fn an_act_that_narrows_asks_for_no_signature_and_no_number() {
    let Office {
        own, member, trust, ..
    } = office();
    let open = lets_in(&turns_it_on(&trust, &own), &own, &member);
    let after = |narrowing| {
        open.after(&Act::Narrow(narrowing), WITH_A_NUMBER_THAT_WAS_TAKEN)
            .unwrap()
    };
    let off = after(Narrowing::TurnOff);
    assert!(!off.list().is_open_to_others());
    assert!(off.list().holds(member.id()));
    let taken_off = after(Narrowing::TakeOff(member.id()));
    assert!(taken_off.list().is_open_to_others());
    assert!(!taken_off.list().holds(member.id()));
    let channel_ended = after(Narrowing::EndChannel(member.id()));
    assert_eq!(channel_ended.files(), open.files());
}

#[test]
fn a_statement_of_this_computer_changes_the_record_that_it_holds() {
    let Office {
        own,
        member,
        group,
        trust,
    } = office();
    let personal = Group::personal(&own);
    let trust = joins(&trust, &own, &personal);
    let removal: Statement = own.states(group.id)(START + 2, remove(&member));
    let after = trust.after(&states(&removal), at(START + DAY)).unwrap();
    let record = after.record(GroupKind::Organization).unwrap();
    assert!(!record.admits(member.id(), START + DAY));
    assert!(matches!(removal.body(), Body::Remove(_)));
    let unchanged = after.record(GroupKind::Personal).unwrap();
    assert_eq!(unchanged.to_bytes(), personal.record.to_bytes());
}

#[test]
fn each_reason_is_told_in_the_words_of_the_protocol() {
    let words = [
        Refusal::NotSigned,
        Refusal::NumberNotValid,
        Refusal::NotAllowedToSign,
        Refusal::NotAMember,
        Refusal::RecordNotValid,
        Refusal::AlreadyInAGroup,
        Refusal::DeviceWasRemoved,
        Refusal::NameNotAllowed,
        Refusal::GroupIsFull,
        Refusal::RecordIsFull,
        Refusal::NotSaved,
    ]
    .map(|reason| reason.to_string());
    assert_eq!(
        words,
        [
            "not signed",
            "number not valid",
            "not allowed to sign",
            "not a member",
            "record not valid",
            "already in a group",
            "device was removed",
            "name not allowed",
            "group is full",
            "record is full",
            "not saved",
        ]
    );
}
