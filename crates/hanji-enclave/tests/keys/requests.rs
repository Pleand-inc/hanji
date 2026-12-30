#![cfg(test)]

use hanji_enclave::request::{KindOfKey, NotUnderstood, Request};

fn request(kind: u8, fields: &[&[u8]]) -> Vec<u8> {
    let mut bytes = vec![kind];
    for field in fields {
        bytes.extend(u32::try_from(field.len()).unwrap().to_be_bytes());
        bytes.extend(*field);
    }
    bytes
}

#[test]
fn each_request_is_read() {
    let requests = [
        (
            request(1, &[&[1]]),
            Request::MakeAKey(KindOfKey::SignsAlone),
        ),
        (
            request(1, &[&[2]]),
            Request::MakeAKey(KindOfKey::AsksForAPerson),
        ),
        (
            request(2, &[b"key"]),
            Request::GivePublicKey {
                of: b"key".to_vec(),
            },
        ),
        (
            request(3, &[b"key", b""]),
            Request::Sign {
                with: b"key".to_vec(),
                message: Vec::new(),
            },
        ),
        (
            request(4, &[b"key", "승인".as_bytes(), b"text"]),
            Request::SignAfterAsking {
                with: b"key".to_vec(),
                message: b"text".to_vec(),
            },
        ),
        (request(5, &[]), Request::TellWhetherKeysCanBeHeld),
    ];
    for (bytes, expected) in requests {
        assert_eq!(Request::read(&bytes), Ok(expected));
    }
}

#[test]
fn what_is_no_request_is_refused_with_its_reason() {
    let refused = [
        (Vec::new(), NotUnderstood::Empty),
        (request(6, &[]), NotUnderstood::UnknownKind(6)),
        (request(1, &[&[3]]), NotUnderstood::UnknownKindOfKey),
        (request(1, &[&[1, 1]]), NotUnderstood::UnknownKindOfKey),
        (request(3, &[b"key"]), NotUnderstood::WrongNumberOfFields(1)),
        (
            request(5, &[b"more"]),
            NotUnderstood::WrongNumberOfFields(1),
        ),
        (vec![2, 0, 0], NotUnderstood::EndsInsideAField),
        (vec![2, 0, 0, 0, 2, 7], NotUnderstood::EndsInsideAField),
    ];
    for (bytes, expected) in refused {
        assert_eq!(Request::read(&bytes), Err(expected));
    }
}
