#![cfg(test)]

use hanji_enclave::hardware::Failure;
use hanji_enclave::request::{KindOfKey, Request};

use crate::answers::has_signed;
use crate::computer::Computer;

#[test]
fn a_device_key_signs_without_a_question() {
    let mut computer = Computer::of_a_person_who_confirms();
    let key = computer.answers(&Request::MakeAKey(KindOfKey::SignsAlone));
    let public_key = computer.answers(&Request::GivePublicKey { of: key.clone() });
    let signature = computer.answers(&Request::Sign {
        with: key,
        message: b"a challenge".to_vec(),
    });
    assert!(has_signed(&public_key, b"a challenge", &signature));
    assert!(!has_signed(&public_key, b"another challenge", &signature));
    assert_eq!(computer.questions, 0);
}

#[test]
fn each_device_key_is_another_one() {
    let mut computer = Computer::of_a_person_who_confirms();
    let make = Request::MakeAKey(KindOfKey::SignsAlone);
    assert_ne!(computer.answers(&make), computer.answers(&make));
}

#[test]
fn a_key_that_this_computer_did_not_wrap_is_not_restored() {
    let mut computer = Computer::of_a_person_who_confirms();
    for of in [b"".to_vec(), b"\x01another".to_vec(), b"\x09key 1".to_vec()] {
        let failure = computer.refuses(&Request::GivePublicKey { of });
        assert!(matches!(failure, Failure::NotRestored(_)), "{failure}");
    }
}

#[test]
fn a_computer_that_can_ask_nobody_makes_no_key() {
    let mut computer = Computer::of_a_person_who_confirms();
    computer.asks_people = false;
    assert_eq!(computer.answers(&Request::TellWhetherKeysCanBeHeld), [0]);
    for kind in [KindOfKey::SignsAlone, KindOfKey::AsksForAPerson] {
        assert_eq!(
            computer.refuses(&Request::MakeAKey(kind)),
            Failure::NobodyCanBeAsked
        );
    }
}

#[test]
fn a_computer_that_can_ask_a_person_says_so() {
    let mut computer = Computer::of_a_person_who_confirms();
    assert_eq!(computer.answers(&Request::TellWhetherKeysCanBeHeld), [1]);
}
