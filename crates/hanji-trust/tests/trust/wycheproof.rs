#![cfg(test)]

use crate::cases::bytes_of;
use hanji_trust::{Signature, SigningKey};

const CASES: &str = include_str!("../cases/wycheproof.txt");

struct Case {
    key: SigningKey,
    text: Vec<u8>,
    signature: Signature,
    holds: bool,
}

fn case_in(line: &str) -> Case {
    let [key, text, signature, holds] =
        <[&str; 4]>::try_from(line.split(' ').collect::<Vec<_>>()).unwrap();
    Case {
        key: SigningKey::from_bytes(bytes_of(key).try_into().unwrap()).unwrap(),
        text: bytes_of(text),
        signature: Signature::from_bytes(bytes_of(signature).try_into().unwrap()),
        holds: holds == "yes",
    }
}

#[test]
fn a_signature_holds_in_the_public_cases_that_say_so_and_in_no_other() {
    let cases = CASES.lines().map(case_in).collect::<Vec<_>>();
    assert_eq!(cases.len(), 218);
    assert_eq!(cases.iter().filter(|case| case.holds).count(), 147);
    for (place, case) in cases.iter().enumerate() {
        let holds = case.key.signed(&case.text, &case.signature);
        assert_eq!(holds, case.holds, "line {}", place + 1);
    }
}
