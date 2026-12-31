#![cfg(test)]

use crate::pairing::{Pairing, another_code_of_that_room, code};
use crate::world::{Device, LATER};
use hanji_channel::{Approving, ApprovingEvent, Code, Joining, JoiningEvent, PairingEnd};

const WRONG_GUESSES: usize = 20;
const BYTES_OF_AN_END: usize = 2;

fn guesses() -> Vec<Code> {
    let mut guesses = vec![code()];
    guesses.extend((0..WRONG_GUESSES).map(|_| another_code_of_that_room()));
    guesses
}

fn sent(bytes: &[u8]) -> String {
    format!("sent {} bytes", bytes.len())
}

fn tried_in_the_place_of_the_member(guess: Code, kept: &[Vec<u8>]) -> Vec<String> {
    let mut end = Approving::begin(guess, 0);
    let mut events = end.entered(0);
    for from_the_new_device in kept.iter().step_by(2) {
        events.extend(end.receive(from_the_new_device, 0));
    }
    let learned = events.into_iter().map(|event| match event {
        ApprovingEvent::Send(bytes) => sent(&bytes),
        ApprovingEvent::CompareWithTheRecord => "read a card".to_owned(),
        ApprovingEvent::AskThePerson(asked) => format!("read the name {}", asked.shown_name),
        ApprovingEvent::Joined => "read the joining".to_owned(),
        ApprovingEvent::Ended(end) => end.to_string(),
    });
    learned.collect()
}

fn tried_in_the_place_of_the_new_device(guess: &Code, kept: &[Vec<u8>]) -> Vec<String> {
    let (mut end, first) = Joining::begin(guess, Device::new(9, "중계 서버").card);
    let mut learned = vec![sent(&first)];
    for from_the_member in kept.iter().skip(1).step_by(2) {
        let events = end.receive(from_the_member, LATER);
        learned.extend(events.into_iter().map(|event| match event {
            JoiningEvent::Send(bytes) => sent(&bytes),
            JoiningEvent::SignWithTheDeviceKey(_) => "took the proof of the member".to_owned(),
            JoiningEvent::AskThePerson(_) => "read a record".to_owned(),
            JoiningEvent::Ended(end) => end.to_string(),
        }));
    }
    learned
}

fn kept_of_a_whole_pairing() -> Vec<Vec<u8>> {
    let mut pairing = Pairing::between(Device::new(1, "맥 미니"), Device::new(2, "집 맥북"));
    pairing.pass();
    pairing.approve();
    pairing.pass();
    pairing.join();
    pairing.pass();
    assert!(pairing.has_joined);
    pairing.passed
}

fn is_the_same_for_every_guess(tried: impl Fn(Code) -> Vec<String>) {
    let outcomes: Vec<_> = guesses().into_iter().map(tried).collect();
    for outcome in &outcomes {
        assert_eq!(*outcome, outcomes[0]);
    }
}

#[test]
fn a_right_guess_and_a_wrong_one_get_the_same_from_what_the_relay_kept_of_a_pairing() {
    let kept = kept_of_a_whole_pairing();
    is_the_same_for_every_guess(|guess| tried_in_the_place_of_the_member(guess, &kept));
    is_the_same_for_every_guess(|guess| tried_in_the_place_of_the_new_device(&guess, &kept));
}

#[test]
fn an_attacker_whose_attempt_failed_holds_nothing_that_tells_its_other_guesses_apart() {
    let member = Device::new(1, "맥 미니");
    let record = member.founds_a_personal_group();
    let ends = (member, Device::new(9, "중계 서버"), record);
    let mut attempt = Pairing::with_codes(ends, code(), &another_code_of_that_room());
    attempt.pass();
    assert_eq!(
        attempt.end_at_the_approving,
        Some(PairingEnd::CodeDidNotMatch)
    );
    let from_the_member: Vec<_> = attempt.passed.iter().skip(1).step_by(2).collect();
    let [_, told_last] = from_the_member.as_slice() else {
        panic!("the member sent more than its exchange and the end: {from_the_member:?}");
    };
    assert_eq!(told_last.len(), BYTES_OF_AN_END);
    is_the_same_for_every_guess(|guess| {
        tried_in_the_place_of_the_new_device(&guess, &attempt.passed)
    });
}

#[test]
fn the_code_that_is_learned_after_the_pairing_reads_nothing_of_what_the_relay_kept() {
    let kept = kept_of_a_whole_pairing();
    for learned in [
        tried_in_the_place_of_the_member(code(), &kept),
        tried_in_the_place_of_the_new_device(&code(), &kept),
    ] {
        let (last, before) = learned.split_last().unwrap();
        assert_eq!(*last, PairingEnd::CodeDidNotMatch.to_string());
        assert!(
            before.iter().all(|one| one.starts_with("sent ")),
            "{learned:?}"
        );
    }
}
