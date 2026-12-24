#![cfg(test)]

use crate::world::{
    Device, TwoComputers, data_in, pass, proof_after, sign, takes_a_proof, two_computers,
};
use hanji_channel::{
    Asking, AskingEvent, AttemptEnd, EarlyRefusal, MILLISECONDS_OF_AN_OPENING, Message, Openings,
    ProvenOpening, VERSION, refusal_of_another_version,
};
use hanji_trust::bytes::array_at_the_start;

const BYTES_BEFORE_THE_VERSION: usize = 17;
const BYTES_OF_AN_IDENTITY: usize = 32;

fn end_after(asking: &mut Asking, bytes: &[u8], now: u64) -> Option<AttemptEnd> {
    match asking.receive(&Message::read(bytes).ok()?, now) {
        Some(AskingEvent::Ended(end)) => Some(end),
        Some(AskingEvent::Sign(_) | AskingEvent::Opened(_)) | None => None,
    }
}

fn answer_of(computers: &TwoComputers, openings: &mut Openings, request: &[u8]) -> Option<Vec<u8>> {
    openings.take_a_request(&computers.known(request)?, 0)
}

fn opens_with(computers: &TwoComputers, proven: ProvenOpening, signer: &Device) -> Vec<u8> {
    let signature = sign(&signer.keys.device, &proven.text_to_sign());
    assert_eq!(proven.call().asking, computers.laptop.id());
    proven.open(&signature, 0).unwrap().1
}

#[test]
fn a_channel_opens_after_both_ends_proved_their_two_keys() {
    let computers = two_computers();
    let (mut viewer, mut holder) = computers.open(0);
    assert_eq!(viewer.call(), holder.call());
    assert_eq!(viewer.call().asking, computers.laptop.id());
    assert_eq!(viewer.call().answering, computers.office.id());
    viewer.write(b"first message of the viewer protocol");
    let events = pass(&mut viewer, &mut holder, 0);
    assert_eq!(data_in(&events), b"first message of the viewer protocol");
}

#[test]
fn a_device_without_one_of_the_two_keys_of_a_member_opens_no_channel() {
    let computers = two_computers();
    let stranger = Device::new(9, "낯선 맥");
    let without_the_channel_key = computers.laptop.with_the_channel_secret_of(&stranger);
    let (_, request) = computers.asks_as(&without_the_channel_key, 0);
    let mut openings = computers.openings();
    assert_eq!(answer_of(&computers, &mut openings, &request), None);
    assert_eq!(openings.count_of_unproven(), 0);

    let without_the_device_key = computers.laptop.with_the_device_key_of(&stranger);
    let (mut asking, request) = computers.asks_as(&without_the_device_key, 0);
    let answer = answer_of(&computers, &mut openings, &request).unwrap();
    let proof = proof_after(&mut asking, &answer, &without_the_device_key).unwrap();
    assert!(takes_a_proof(&mut openings, &proof, 0).is_none());
    assert_eq!(openings.count_of_unproven(), 0);
}

#[test]
fn an_answering_end_without_one_of_the_two_keys_is_not_proven() {
    let computers = two_computers();
    let stranger = Device::new(9, "낯선 맥");
    let (mut asking, request) = computers.asks(0);
    let known = computers.known(&request).unwrap();
    let mut without_the_channel_key = Openings::at(computers.office.id(), stranger.secret());
    assert_eq!(without_the_channel_key.take_a_request(&known, 0), None);

    let mut answer = answer_of(&computers, &mut computers.openings(), &request).unwrap();
    let last = answer.len() - 1;
    answer[last] ^= 1;
    assert_eq!(
        end_after(&mut asking, &answer, 0),
        Some(AttemptEnd::OtherEndNotProven)
    );

    let (mut asking, proven) = computers.proven(&mut computers.openings(), 0);
    let by_the_wrong_key = opens_with(&computers, proven, &stranger);
    assert_eq!(
        end_after(&mut asking, &by_the_wrong_key, 0),
        Some(AttemptEnd::OtherEndNotProven)
    );
}

#[test]
fn an_answer_of_an_earlier_opening_proves_nothing() {
    let computers = two_computers();
    let mut openings = computers.openings();
    let (_, earlier_request) = computers.asks(0);
    let earlier_answer = answer_of(&computers, &mut openings, &earlier_request).unwrap();
    let (mut asking, request) = computers.asks(0);
    let of_this_attempt = [&earlier_answer[..1], &request[1..17], &earlier_answer[17..]].concat();
    assert_eq!(
        end_after(&mut asking, &of_this_attempt, 0),
        Some(AttemptEnd::OtherEndNotProven)
    );

    let (mut asking, _) = computers.asks(0);
    assert_eq!(end_after(&mut asking, &earlier_answer, 0), None);
}

#[test]
fn another_member_that_gets_the_request_does_not_pass_as_the_chosen_computer() {
    let mut computers = two_computers();
    let other = Device::new(3, "맥 미니");
    computers
        .office
        .approves(&mut computers.record, &other.card);
    let (mut asking, request) = computers.asks(0);
    let known = computers.known(&request).unwrap();
    let mut at_the_other = Openings::at(other.id(), other.secret());
    assert_eq!(at_the_other.take_a_request(&known, 0), None);

    let mut as_the_chosen_one = Openings::at(computers.office.id(), other.secret());
    assert_eq!(as_the_chosen_one.take_a_request(&known, 0), None);

    let (_, to_the_other) = {
        let elsewhere = TwoComputers {
            laptop: computers.laptop.clone(),
            office: other.clone(),
            record: computers.record.clone(),
        };
        elsewhere.asks(0)
    };
    let led_astray = [&request[..17], &to_the_other[17..]].concat();
    let known = computers.known(&led_astray).unwrap();
    assert_eq!(at_the_other.take_a_request(&known, 0), None);

    let answer = answer_of(&computers, &mut at_the_other, &to_the_other).unwrap();
    let as_if_of_the_chosen_one = [&answer[..1], &request[1..17], &answer[17..]].concat();
    assert_eq!(
        end_after(&mut asking, &as_if_of_the_chosen_one, 0),
        Some(AttemptEnd::OtherEndNotProven)
    );
}

#[test]
fn a_replayed_opening_opens_no_channel() {
    let computers = two_computers();
    let mut openings = computers.openings();
    let (mut asking, request) = computers.asks(0);
    let answer = answer_of(&computers, &mut openings, &request).unwrap();
    let proof = proof_after(&mut asking, &answer, &computers.laptop).unwrap();
    assert!(takes_a_proof(&mut openings, &proof, 0).is_some());
    assert!(takes_a_proof(&mut openings, &proof, 0).is_none());

    assert!(answer_of(&computers, &mut openings, &request).is_some());
    assert!(takes_a_proof(&mut openings, &proof, 0).is_none());
}

#[test]
fn a_changed_byte_of_an_opening_opens_no_channel() {
    let computers = two_computers();
    let (_, request) = computers.asks(0);
    for place in 0..request.len() {
        let (_, mut changed) = computers.asks(0);
        changed[place] ^= 1;
        let mut openings = computers.openings();
        let answer = answer_of(&computers, &mut openings, &changed);
        assert_eq!(answer, None, "byte {place}");
    }

    let length = answer_of(&computers, &mut computers.openings(), &request)
        .unwrap()
        .len();
    for place in 0..length {
        let (mut asking, request) = computers.asks(0);
        let mut answer = answer_of(&computers, &mut computers.openings(), &request).unwrap();
        answer[place] ^= 1;
        let proof = proof_after(&mut asking, &answer, &computers.laptop);
        assert_eq!(proof, None, "byte {place}");
    }
}

#[test]
fn a_changed_byte_of_a_proof_opens_no_channel() {
    let computers = two_computers();
    let length_of_a_proof = 17 + 1 + 64 + 16;
    for place in 0..length_of_a_proof {
        let mut openings = computers.openings();
        let (mut asking, request) = computers.asks(0);
        let answer = answer_of(&computers, &mut openings, &request).unwrap();
        let mut proof = proof_after(&mut asking, &answer, &computers.laptop).unwrap();
        assert_eq!(proof.len(), length_of_a_proof);
        proof[place] ^= 1;
        let proven = takes_a_proof(&mut openings, &proof, 0);
        assert!(proven.is_none(), "byte {place} of the asking end");
    }
    for place in 0..=length_of_a_proof {
        let (mut asking, proven) = computers.proven(&mut computers.openings(), 0);
        let mut proof = opens_with(&computers, proven, &computers.office);
        assert_eq!(proof.len(), length_of_a_proof + 1);
        proof[place] ^= 1;
        let event = Message::read(&proof)
            .ok()
            .and_then(|message| asking.receive(&message, 0));
        let is_open = matches!(event, Some(AskingEvent::Opened(_)));
        assert!(!is_open, "byte {place} of the answering end");
    }
}

#[test]
fn a_request_whose_group_or_devices_were_changed_opens_no_channel() {
    let mut computers = two_computers();
    let third = Device::new(3, "맥 미니");
    computers
        .office
        .approves(&mut computers.record, &third.card);
    let (_, request) = computers.asks(0);
    let first_identity = BYTES_BEFORE_THE_VERSION + 2;
    let other_group = third.founds_a_personal_group().group();
    let replaced = [
        (0, *other_group.bytes()),
        (1, *third.id().bytes()),
        (2, *third.id().bytes()),
    ]
    .map(|(which, identity)| {
        let place = first_identity + which * BYTES_OF_AN_IDENTITY;
        let mut changed = request.clone();
        changed[place..place + BYTES_OF_AN_IDENTITY].copy_from_slice(&identity);
        changed
    });
    for (which, changed) in replaced.iter().enumerate() {
        let Ok(Message::Request(request)) = Message::read(changed) else {
            panic!("a changed request is still a request");
        };
        let asking = computers.record.card_of(request.call.asking).unwrap();
        let known = hanji_channel::KnownRequest::of(request.clone(), asking).unwrap();
        for own in [&computers.office, &third] {
            let mut openings = Openings::at(own.id(), own.secret());
            assert_eq!(openings.take_a_request(&known, 0), None, "part {which}");
        }
    }
}

#[test]
fn a_request_of_a_known_device_is_not_known_by_the_card_of_another() {
    let computers = two_computers();
    let (_, request) = computers.asks(0);
    let Ok(Message::Request(request)) = Message::read(&request) else {
        panic!("this is a request");
    };
    let known = hanji_channel::KnownRequest::of(request, &computers.office.card);
    assert!(known.is_none());
}

#[test]
fn a_changed_version_is_refused_with_the_version_of_the_holder_and_opens_nothing() {
    let computers = two_computers();
    let (mut asking, mut request) = computers.asks(0);
    request[BYTES_BEFORE_THE_VERSION] = 9;
    let Ok(Message::RequestOfAnotherVersion { number, version }) = Message::read(&request) else {
        panic!("the version is another one");
    };
    assert_eq!(version, 0x0901);
    let made_up = refusal_of_another_version(number);
    assert_eq!(end_after(&mut asking, &made_up, 0), None);
    assert!(matches!(
        asking.tick(MILLISECONDS_OF_AN_OPENING),
        Some(AskingEvent::Ended(AttemptEnd::NotAnswered))
    ));
}

#[test]
fn an_early_refusal_ends_the_attempt_with_what_it_says() {
    let computers = two_computers();
    for (refusal, end) in [
        (
            EarlyRefusal::VersionNotSupported {
                version_of_the_holder: VERSION + 1,
            },
            AttemptEnd::VersionNotSupported {
                version_of_the_holder: VERSION + 1,
            },
        ),
        (EarlyRefusal::TooManyOpenings, AttemptEnd::TooManyOpenings),
    ] {
        let (mut asking, _) = computers.asks(0);
        let refused = Message::Refused(asking.call().number, refusal).to_bytes();
        assert_eq!(end_after(&mut asking, &refused, 0), Some(end));
        assert!(asking.tick(MILLISECONDS_OF_AN_OPENING).is_none());
    }
    let (mut asking, _) = computers.asks(0);
    let not_open = Message::NotOpen(asking.call().number).to_bytes();
    assert_eq!(
        end_after(&mut asking, &not_open, 0),
        Some(AttemptEnd::NotAnswered)
    );
    let (mut asking, _) = computers.asks(0);
    assert!(matches!(
        asking.not_connected(),
        Some(AskingEvent::Ended(AttemptEnd::NotAnswered))
    ));
}

#[test]
fn a_proven_device_that_is_not_let_in_is_told_so_under_the_proof_of_the_computer() {
    let computers = two_computers();
    for (is_a_member, end) in [
        (true, AttemptEnd::NotLetIn),
        (false, AttemptEnd::NotAMember),
    ] {
        let (mut asking, proven) = computers.proven(&mut computers.openings(), 0);
        let signature = sign(&computers.office.keys.device, &proven.text_to_sign());
        let refused = if is_a_member {
            proven.refuse_as_not_let_in(&signature)
        } else {
            proven.refuse_as_not_a_member(&signature)
        }
        .unwrap();
        assert_eq!(end_after(&mut asking, &refused, 0), Some(end));
    }
}

#[test]
fn an_opening_that_is_not_proven_within_ten_seconds_is_given_up_at_both_ends() {
    let computers = two_computers();
    let mut openings = computers.openings();
    let (mut asking, request) = computers.asks(0);
    assert!(asking.tick(MILLISECONDS_OF_AN_OPENING - 1).is_none());
    let answer = answer_of(&computers, &mut openings, &request).unwrap();
    assert_eq!(openings.gives_one_up_at(), Some(MILLISECONDS_OF_AN_OPENING));
    openings.tick(MILLISECONDS_OF_AN_OPENING - 1);
    assert_eq!(openings.count_of_unproven(), 1);

    let proof = proof_after(&mut asking, &answer, &computers.laptop).unwrap();
    assert!(takes_a_proof(&mut openings, &proof, MILLISECONDS_OF_AN_OPENING).is_none());
    assert_eq!(openings.count_of_unproven(), 0);
    assert_eq!(openings.gives_one_up_at(), None);
    assert!(matches!(
        asking.tick(MILLISECONDS_OF_AN_OPENING),
        Some(AskingEvent::Ended(AttemptEnd::NotAnswered))
    ));
}

#[test]
fn a_device_that_asks_again_and_again_holds_one_opening() {
    let mut computers = two_computers();
    let other = Device::new(3, "맥 미니");
    computers
        .office
        .approves(&mut computers.record, &other.card);
    let mut openings = computers.openings();
    for _ in 0..100 {
        let (_, request) = computers.asks(0);
        assert!(answer_of(&computers, &mut openings, &request).is_some());
        assert_eq!(openings.count_of_unproven(), 1);
    }
    let (mut asking, request) = computers.asks_as(&other, 0);
    let answer = answer_of(&computers, &mut openings, &request).unwrap();
    assert_eq!(openings.count_of_unproven(), 2);
    let proof = proof_after(&mut asking, &answer, &other).unwrap();
    let proven = takes_a_proof(&mut openings, &proof, 0).unwrap();
    assert_eq!(proven.call().asking, other.id());
}

#[test]
fn a_ninth_opening_is_refused_and_a_replayed_request_takes_the_place_of_its_own_device() {
    let mut computers = two_computers();
    let others = [3, 4, 5, 6, 7, 8, 9, 10].map(|number| Device::new(number, "맥"));
    for other in &others {
        computers
            .office
            .approves(&mut computers.record, &other.card);
    }
    let mut openings = computers.openings();
    for other in &others {
        let (_, request) = computers.asks_as(other, 0);
        assert!(answer_of(&computers, &mut openings, &request).is_some());
    }
    assert_eq!(openings.count_of_unproven(), 8);
    let (mut ninth, request) = computers.asks(0);
    let refused = answer_of(&computers, &mut openings, &request).unwrap();
    assert_eq!(
        end_after(&mut ninth, &refused, 0),
        Some(AttemptEnd::TooManyOpenings)
    );
    let (_, again) = computers.asks_as(&others[0], 0);
    let answer = answer_of(&computers, &mut openings, &again).unwrap();
    assert!(matches!(Message::read(&answer), Ok(Message::Answer(_))));
    assert_eq!(openings.count_of_unproven(), 8);
}

#[test]
fn a_request_that_does_not_hold_leaves_the_opening_of_its_device() {
    let computers = two_computers();
    let mut openings = computers.openings();
    let (_, genuine) = computers.asks(0);
    assert!(answer_of(&computers, &mut openings, &genuine).is_some());
    let (_, mut changed) = computers.asks(0);
    let last = changed.len() - 1;
    changed[last] ^= 1;
    assert_eq!(answer_of(&computers, &mut openings, &changed), None);
    let (number, _) = array_at_the_start(&genuine[1..]).unwrap();
    assert!(openings.holds(hanji_channel::ChannelNumber::from_bytes(number)));
}
