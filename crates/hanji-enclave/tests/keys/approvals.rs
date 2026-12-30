#![cfg(test)]

use hanji_enclave::hardware::Failure;
use hanji_enclave::request::{KindOfKey, Request};

use crate::answers::has_signed;
use crate::computer::Computer;

const MAKE: Request = Request::MakeAKey(KindOfKey::AsksForAPerson);

fn signing_with(key: &[u8]) -> Request {
    Request::SignAfterAsking {
        with: key.to_vec(),
        message: b"a statement".to_vec(),
    }
}

#[test]
fn each_signature_of_an_approval_key_asks_the_person_again() {
    let mut computer = Computer::of_a_person_who_confirms();
    let key = computer.answers(&MAKE);
    let asked = computer.questions;
    let public_key = computer.answers(&Request::GivePublicKey { of: key.clone() });
    assert_eq!(computer.questions, asked);
    for number in 1..=2 {
        let signature = computer.answers(&signing_with(&key));
        assert!(has_signed(&public_key, b"a statement", &signature));
        assert_eq!(computer.questions, asked + number);
    }
}

#[test]
fn nothing_is_signed_when_the_person_does_not_confirm() {
    let mut computer = Computer::of_a_person_who_confirms();
    let key = computer.answers(&MAKE);
    computer.person_confirms = false;
    assert_eq!(computer.refuses(&signing_with(&key)), Failure::NotConfirmed);
}

#[test]
fn no_approval_key_is_made_when_the_person_does_not_confirm() {
    let mut computer = Computer::of_a_person_who_confirms();
    computer.person_confirms = false;
    assert_eq!(computer.refuses(&MAKE), Failure::NotConfirmed);
}

#[test]
fn each_approval_key_is_another_one() {
    let mut computer = Computer::of_a_person_who_confirms();
    let public_keys = [computer.answers(&MAKE), computer.answers(&MAKE)]
        .map(|of| computer.answers(&Request::GivePublicKey { of }));
    assert_ne!(public_keys[0], public_keys[1]);
}

#[test]
fn an_approval_key_does_not_sign_for_another_person() {
    let mut computer = Computer::of_a_person_who_confirms();
    let key = computer.answers(&MAKE);
    computer.secret_of_the_person = 2;
    let failure = computer.refuses(&signing_with(&key));
    assert!(matches!(failure, Failure::NotRestored(_)), "{failure}");
}
