use hanji_holder::enclave::{Failure, KeyKind, Question};

use crate::world::Pretended;

const WRAPPED: [u8; 324] = [0xee; 324];

#[test]
fn a_key_is_made_of_the_kind_that_was_asked_for_and_given_back_wrapped() {
    for (kind, byte) in [(KeyKind::Device, 1), (KeyKind::Approval, 2)] {
        let pretended = Pretended::that_answers(&WRAPPED);
        assert_eq!(pretended.enclave().make_a_key(kind).unwrap(), WRAPPED);
        assert_eq!(pretended.request(), [1, 0, 0, 0, 1, byte]);
    }
}

#[test]
fn the_public_key_of_a_wrapped_key_is_asked_for() {
    let pretended = Pretended::that_answers(&[4; 65]);
    let key = pretended.enclave().public_key(&WRAPPED).unwrap();
    assert_eq!(key, [4; 65]);
    let expected = [[2, 0, 0, 1, 0x44].as_slice(), &WRAPPED].concat();
    assert_eq!(pretended.request(), expected);
}

#[test]
fn a_signature_is_asked_for_with_the_message_itself() {
    let pretended = Pretended::that_answers(&[9; 64]);
    let signature = pretended.enclave().sign(&WRAPPED, b"hi").unwrap();
    assert_eq!(signature, [9; 64]);
    let expected = [
        [3, 0, 0, 1, 0x44].as_slice(),
        &WRAPPED,
        &[0, 0, 0, 2],
        b"hi",
    ]
    .concat();
    assert_eq!(pretended.request(), expected);
}

#[test]
fn a_signature_after_a_question_carries_the_reason_before_the_message() {
    let pretended = Pretended::that_answers(&[9; 64]);
    let question = Question {
        reason: "맥북".to_owned(),
        message: b"hi".to_vec(),
    };
    let signature = pretended
        .enclave()
        .sign_after_asking(&WRAPPED, &question)
        .unwrap();
    assert_eq!(signature, [9; 64]);
    let expected = [
        [4, 0, 0, 1, 0x44].as_slice(),
        &WRAPPED,
        &[0, 0, 0, 6],
        "맥북".as_bytes(),
        &[0, 0, 0, 2],
        b"hi",
    ]
    .concat();
    assert_eq!(pretended.request(), expected);
}

#[test]
fn the_program_is_started_for_a_signature_and_has_ended_when_the_signature_is_given_back() {
    for asks_the_person in [false, true] {
        let pretended = Pretended::that_answers(&[9; 64]);
        let enclave = pretended.enclave();
        assert!(!pretended.was_started());
        let signed = if asks_the_person {
            let question = Question {
                reason: "맥북".to_owned(),
                message: b"an approval".to_vec(),
            };
            enclave.sign_after_asking(&WRAPPED, &question)
        } else {
            enclave.sign(&WRAPPED, b"a challenge")
        };
        assert_eq!(signed.unwrap(), [9; 64]);
        assert!(pretended.was_started());
        assert!(!pretended.is_running());
    }
}

#[test]
fn a_computer_says_whether_it_has_a_secure_enclave() {
    for (answer, expected) in [(1, true), (0, false)] {
        let pretended = Pretended::that_answers(&[answer]);
        assert_eq!(pretended.enclave().is_there().unwrap(), expected);
        assert_eq!(pretended.request(), [5]);
    }
}

#[test]
fn an_answer_of_another_form_is_refused() {
    let nothing = Pretended::that_answers(&[]);
    assert!(matches!(
        nothing.enclave().make_a_key(KeyKind::Device),
        Err(Failure::NoKeyInTheAnswer)
    ));
    let one_too_many = Pretended::that_answers(&[4; 66]);
    assert!(matches!(
        one_too_many.enclave().public_key(&WRAPPED),
        Err(Failure::OfAnotherLength(_))
    ));
    let one_too_few = Pretended::that_answers(&[9; 63]);
    assert!(matches!(
        one_too_few.enclave().sign(&WRAPPED, b"hi"),
        Err(Failure::OfAnotherLength(_))
    ));
    let another_byte = Pretended::that_answers(&[2]);
    assert!(matches!(
        another_byte.enclave().is_there(),
        Err(Failure::NeitherYesNorNo(2))
    ));
}
