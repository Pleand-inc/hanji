use std::time::Instant;

#[cfg(windows)]
use hanji_holder::enclave::KeyKind;
use hanji_holder::enclave::{Failure, LONGEST_WAIT_WITHOUT_A_QUESTION, Question};

use crate::world::Pretended;

#[test]
fn a_program_that_does_not_answer_a_signature_without_a_question_is_ended_after_ten_seconds() {
    let pretended = Pretended::that_answers_after(25, &[9; 64]);
    let began = Instant::now();
    let failure = pretended.enclave().sign(&[1], b"hi").unwrap_err();
    assert!(matches!(failure, Failure::NotInTime), "{failure:?}");
    let passed = began.elapsed();
    assert!(passed >= LONGEST_WAIT_WITHOUT_A_QUESTION);
    assert!(passed < 2 * LONGEST_WAIT_WITHOUT_A_QUESTION, "{passed:?}");
    assert!(!pretended.is_running());
}

#[test]
fn a_person_may_take_longer_than_that_to_answer_a_question() {
    let pretended = Pretended::that_answers_after(12, &[9; 64]);
    let question = Question {
        reason: "why".to_owned(),
        message: b"hi".to_vec(),
    };
    let signature = pretended.enclave().sign_after_asking(&[1], &question);
    assert_eq!(signature.unwrap(), [9; 64]);
}

#[cfg(windows)]
#[test]
fn a_person_may_take_longer_than_that_until_an_approval_key_is_made() {
    let pretended = Pretended::that_answers_after(12, &[7; 97]);
    let made = pretended.enclave().make_a_key(KeyKind::Approval);
    assert_eq!(made.unwrap(), [7; 97]);
}
