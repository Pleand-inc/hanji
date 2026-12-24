#![cfg(test)]

use crate::pairing::{
    Pairing, another_code_of_that_room, approved_with_a_record_of_two_messages, code,
};
use crate::world::{Device, LATER, card_of, sign};
use hanji_channel::{
    Approving, ApprovingEvent, Failure, Joining, JoiningEvent, PairingEnd, TextsToSign,
};
use hanji_trust::{Card, Record, Signature};
use std::collections::BTreeMap;

const MESSAGES_BEFORE_THE_PROOF: usize = 4;

fn ends() -> (Device, Device) {
    (Device::new(1, "맥 미니"), Device::new(2, "집 맥북"))
}

fn run_with_a_changed_byte(ends: &(Device, Device), message: usize, place: usize) -> Pairing {
    let mut pairing = Pairing::between(ends.0.clone(), ends.1.clone());
    let change = |number: usize, mut bytes: Vec<u8>| {
        if number == message {
            bytes[place] ^= 1;
        }
        bytes
    };
    pairing.pass_with(change);
    if pairing.asked_at_the_approving.is_empty() || pairing.end_at_the_approving.is_some() {
        return pairing;
    }
    pairing.approve();
    pairing.pass_with(change);
    if !pairing.asked_at_the_joining.is_empty() {
        pairing.join();
        pairing.pass_with(change);
    }
    pairing
}

fn lengths_of_the_messages(ends: &(Device, Device)) -> Vec<usize> {
    let whole = run_with_a_changed_byte(ends, usize::MAX, 0);
    assert!(whole.has_joined);
    whole.passed.iter().map(Vec::len).collect()
}

#[test]
fn a_changed_byte_before_the_proof_ends_the_pairing_before_anything_is_told() {
    let ends = ends();
    let lengths = lengths_of_the_messages(&ends);
    for (message, length) in lengths.iter().enumerate().take(MESSAGES_BEFORE_THE_PROOF) {
        for place in 0..*length {
            let pairing = run_with_a_changed_byte(&ends, message, place);
            let ended = [pairing.end_at_the_approving, pairing.end_at_the_joining];
            assert!(
                ended.contains(&Some(PairingEnd::CodeDidNotMatch)),
                "byte {place} of message {message}: {ended:?}"
            );
            assert_eq!(pairing.asked_at_the_approving, []);
            assert!(pairing.asked_at_the_joining.is_empty());
        }
    }
}

#[test]
fn a_changed_byte_after_the_proof_breaks_the_pairing_at_the_end_that_receives_it() {
    let ends = ends();
    let lengths = lengths_of_the_messages(&ends);
    let of_the_new_device = [true, false, true];
    let after_the_proof = lengths.iter().enumerate().skip(MESSAGES_BEFORE_THE_PROOF);
    let mut ended = BTreeMap::new();
    for ((message, length), is_of_the_new_device) in after_the_proof.zip(of_the_new_device) {
        for place in (0..*length).step_by(61).chain([length - 1]) {
            let pairing = run_with_a_changed_byte(&ends, message, place);
            let end = if is_of_the_new_device {
                pairing.end_at_the_approving
            } else {
                pairing.end_at_the_joining
            };
            assert_eq!(end, Some(PairingEnd::PairingBroken), "{message} {place}");
            assert!(!pairing.has_joined);
            ended.insert(message, pairing.record.count_of_statements());
        }
    }
    assert_eq!(ended, BTreeMap::from([(4, 1), (5, 2), (6, 2)]));
}

#[test]
fn an_end_that_finds_a_changed_message_is_silent_and_the_other_learns_it_from_the_end_of_the_room()
{
    let ends = ends();
    let (card, record) = (MESSAGES_BEFORE_THE_PROOF, MESSAGES_BEFORE_THE_PROOF + 1);
    let (of_the_kind, of_what_is_sealed) = (0, 20);
    for (changed, place) in [
        (card, of_the_kind),
        (card, of_what_is_sealed),
        (record, of_the_kind),
        (record, of_what_is_sealed),
    ] {
        let mut pairing = run_with_a_changed_byte(&ends, changed, place);
        assert_eq!(pairing.passed.len(), changed + 1);
        let finds_it_and_the_other = if changed == card {
            let events = pairing.joining.left();
            pairing.note_at_the_joining(events);
            (pairing.end_at_the_approving, pairing.end_at_the_joining)
        } else {
            let events = pairing.approving.left();
            pairing.note_at_the_approving(events);
            (pairing.end_at_the_joining, pairing.end_at_the_approving)
        };
        assert_eq!(
            finds_it_and_the_other,
            (
                Some(PairingEnd::PairingBroken),
                Some(PairingEnd::OtherEndLeft)
            )
        );
    }
}

fn is_in_no_group(new_device: &Pairing) -> bool {
    new_device.asked_at_the_joining.is_empty() && !new_device.has_joined
}

#[test]
fn a_message_that_comes_twice_breaks_the_pairing_at_the_approving_end() {
    let (member, new) = ends();
    let mut pairing = Pairing::between(member, new);
    pairing.pass();
    assert!(pairing.approving.may_be_approved(0));
    let card = pairing.passed[MESSAGES_BEFORE_THE_PROOF].clone();
    pairing.to_the_approving.push_back(card);
    pairing.pass();
    assert_eq!(
        pairing.end_at_the_approving,
        Some(PairingEnd::PairingBroken)
    );
    assert!(!pairing.approving.may_be_approved(0));
    assert!(is_in_no_group(&pairing));
}

#[test]
fn messages_in_another_order_break_the_pairing_at_the_new_device() {
    let mut pairing = approved_with_a_record_of_two_messages();
    pairing.to_the_joining.swap(0, 1);
    pairing.pass();
    assert_eq!(pairing.end_at_the_joining, Some(PairingEnd::PairingBroken));
    assert!(is_in_no_group(&pairing));
}

#[test]
fn a_message_that_comes_back_breaks_the_pairing_at_the_device_that_sent_it() {
    let (member, new) = ends();
    let mut pairing = Pairing::between(member, new);
    pairing.pass();
    let card = pairing.passed[MESSAGES_BEFORE_THE_PROOF].clone();
    pairing.to_the_joining.push_back(card);
    pairing.pass();
    assert_eq!(pairing.end_at_the_joining, Some(PairingEnd::PairingBroken));
    assert!(is_in_no_group(&pairing));
}

#[test]
fn a_relay_that_answers_each_end_without_the_secret_learns_nothing() {
    let (member, new) = ends();
    let attacker = Device::new(9, "중계 서버");
    let record = member.founds_a_personal_group();
    let mut at_the_member = Pairing::with_codes(
        (member, attacker.clone(), record),
        code(),
        &another_code_of_that_room(),
    );
    at_the_member.pass();
    let elsewhere = attacker.founds_a_personal_group();
    let mut at_the_new_device = Pairing::with_codes(
        (attacker, new, elsewhere),
        another_code_of_that_room(),
        &code(),
    );
    at_the_new_device.pass();
    assert_eq!(
        at_the_member.end_at_the_approving,
        Some(PairingEnd::CodeDidNotMatch)
    );
    assert_eq!(
        at_the_new_device.end_at_the_joining,
        Some(PairingEnd::CodeDidNotMatch)
    );
    for pairing in [at_the_member, at_the_new_device] {
        assert_eq!(pairing.asked_at_the_approving, []);
        assert!(pairing.asked_at_the_joining.is_empty());
        assert_eq!(pairing.record.count_of_statements(), 1);
    }
}

type Signatures = (Signature, Signature);

fn end_after(card: &Card, signs: impl FnMut(&TextsToSign) -> Signatures) -> PairingEnd {
    let member = Device::new(1, "맥 미니");
    let mut record = member.founds_a_personal_group();
    let other = Device::new(3, "회사 맥");
    member.approves(&mut record, &other.card);
    end_with_the_record((&record, card), signs)
}

fn end_with_the_record(
    (record, card): (&Record, &Card),
    mut signs: impl FnMut(&TextsToSign) -> Signatures,
) -> PairingEnd {
    let mut approving = Approving::begin(code(), 0);
    let (mut joining, first) = Joining::begin(&code(), card.clone());
    let mut to_the_approving = vec![first];
    let mut events = approving.entered(0);
    let more_rounds_than_a_pairing_has = 20;
    for _ in 0..more_rounds_than_a_pairing_has {
        let mut to_the_joining = Vec::new();
        for bytes in std::mem::take(&mut to_the_approving) {
            events.extend(approving.receive(&bytes, 0));
        }
        for event in std::mem::take(&mut events) {
            match event {
                ApprovingEvent::Send(bytes) => to_the_joining.push(bytes),
                ApprovingEvent::CompareWithTheRecord => {
                    events.extend(approving.compare_with(record, LATER));
                }
                ApprovingEvent::Ended(end) => return end,
                ApprovingEvent::AskThePerson(_) => panic!("the person is asked"),
                ApprovingEvent::Joined => panic!("the device joined"),
            }
        }
        for bytes in to_the_joining {
            for event in joining.receive(&bytes, LATER) {
                match event {
                    JoiningEvent::Send(bytes) => to_the_approving.push(bytes),
                    JoiningEvent::Sign(texts) => {
                        let (device, approval) = signs(&texts);
                        for sent in joining.introduce(&device, &approval).unwrap() {
                            if let JoiningEvent::Send(bytes) = sent {
                                to_the_approving.push(bytes);
                            }
                        }
                    }
                    JoiningEvent::AskThePerson(_) | JoiningEvent::Ended(_) => {}
                }
            }
        }
    }
    panic!("the pairing did not end");
}

fn signs_as(device: &Device) -> impl Fn(&TextsToSign) -> Signatures {
    move |texts| {
        (
            sign(&device.keys.device, &texts.for_the_device_key),
            sign(&device.keys.approval, &texts.for_the_approval_key),
        )
    }
}

#[test]
fn a_device_whose_signatures_do_not_both_hold_is_refused_before_a_question() {
    let new = Device::new(2, "집 맥북");
    let other = Device::new(4, "낯선 맥");
    let one_of_two = [
        end_after(&new.card, |texts| {
            (signs_as(&new)(texts).0, signs_as(&other)(texts).1)
        }),
        end_after(&new.card, |texts| {
            (signs_as(&other)(texts).0, signs_as(&new)(texts).1)
        }),
    ];
    let over_another_name = end_after(&new.card, |texts| {
        let named = |text: &[u8]| {
            let own = new.card.to_bytes().unwrap();
            let other = card_of(
                (&new.keys.device, &new.keys.approval),
                *new.card.keys().channel(),
                "다른 이름",
            );
            [&text[..text.len() - own.len()], &other.to_bytes().unwrap()].concat()
        };
        signs_as(&new)(&TextsToSign {
            for_the_device_key: named(&texts.for_the_device_key),
            for_the_approval_key: named(&texts.for_the_approval_key),
        })
    });
    let of_another_use = end_after(&new.card, |texts| {
        signs_as(&new)(&TextsToSign {
            for_the_device_key: texts.for_the_approval_key.clone(),
            for_the_approval_key: texts.for_the_device_key.clone(),
        })
    });
    let swapped = card_of(
        (&new.keys.approval, &new.keys.device),
        *new.card.keys().channel(),
        "집 맥북",
    );
    let with_swapped_keys = end_after(&swapped, signs_as(&new));
    for end in one_of_two
        .into_iter()
        .chain([over_another_name, of_another_use, with_swapped_keys])
    {
        assert_eq!(end, PairingEnd::KeysNotProven);
    }
}

#[test]
fn a_signature_of_an_earlier_pairing_does_not_hold() {
    let (new, other) = (Device::new(2, "집 맥북"), Device::new(4, "낯선 맥"));
    let mut made_earlier = Vec::new();
    end_after(&new.card, |texts| {
        made_earlier.push(signs_as(&new)(texts));
        signs_as(&other)(texts)
    });
    let of_an_earlier_one = made_earlier.pop().unwrap();
    assert_eq!(
        end_after(&new.card, |_| of_an_earlier_one),
        PairingEnd::KeysNotProven
    );
}

#[test]
fn a_key_under_which_the_record_names_another_device_is_refused() {
    let (member, new) = ends();
    let other = Device::new(3, "회사 맥");
    let mut record = member.founds_a_personal_group();
    member.approves(&mut record, &other.card);
    let card = card_of(
        (&new.keys.device, &new.keys.approval),
        *other.card.keys().channel(),
        "집 맥북",
    );
    assert_eq!(
        end_with_the_record((&record, &card), signs_as(&new)),
        PairingEnd::KeysNotProven
    );
}

#[test]
fn a_name_outside_the_bounds_is_refused_before_a_question() {
    for name in ["가".repeat(65), " \n".to_owned(), "\u{202E}".to_owned()] {
        let new = Device::new(2, &name);
        assert_eq!(
            end_after(&new.card, signs_as(&new)),
            PairingEnd::NameNotAllowed
        );
    }
}

#[test]
fn a_device_of_a_name_that_is_taken_is_told_apart_and_its_digits_are_its_own() {
    let (member, expected) = (Device::new(1, "집 맥북"), Device::new(2, "집 맥북"));
    let stranger = Device::new(9, "집 맥북\u{200B}");
    let mut pairing = Pairing::between(member, stranger);
    pairing.pass();
    let [asked] = pairing.asked_at_the_approving.as_slice() else {
        panic!("the person is asked once");
    };
    assert!(asked.is_name_taken);
    assert!(asked.shown_name.ends_with("(2)"));
    assert_eq!(asked.digits, pairing.new.card.keys().digits());
    assert_ne!(asked.digits, expected.card.keys().digits());
}

#[test]
fn a_record_that_does_not_admit_both_ends_is_not_shown_to_the_person() {
    let (member, new) = ends();
    let mut with_a_stranger = Pairing::between(member.clone(), new.clone());
    with_a_stranger.pass();
    member.approves(&mut with_a_stranger.record, &new.card);
    let events = with_a_stranger
        .approving
        .approve(&with_a_stranger.record, Device::new(9, "낯선 맥").id())
        .unwrap();
    with_a_stranger.note_at_the_approving(events);

    let mut with_a_removal = Pairing::between(member.clone(), new.clone());
    with_a_removal.pass();
    member.removes(&mut with_a_removal.record, new.id());
    with_a_removal.approve();

    for mut pairing in [with_a_stranger, with_a_removal] {
        pairing.pass();
        assert!(pairing.asked_at_the_joining.is_empty());
        assert_eq!(pairing.end_at_the_joining, Some(PairingEnd::RecordNotValid));
        assert_eq!(
            pairing.end_at_the_approving,
            Some(PairingEnd::RecordNotValid)
        );
    }
}

#[test]
fn a_device_is_not_told_that_it_is_approved_before_the_record_holds_it() {
    let (member, new) = ends();
    let mut pairing = Pairing::between(member, new);
    pairing.pass();
    let refused = pairing
        .approving
        .approve(&pairing.record, pairing.member.id());
    assert!(matches!(refused, Err(Failure::NotApprovedInTheRecord)));
    pairing.approve();
    pairing.pass();
    assert_eq!(pairing.asked_at_the_joining.len(), 1);
}
