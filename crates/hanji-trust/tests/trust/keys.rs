#![cfg(test)]

use crate::world::{Device, public_part};
use hanji_trust::bytes::Unreadable;
use hanji_trust::{
    ChannelKey, Connection, ConnectionKind, GroupId, Keys, Purpose, SigningKey, digest_for,
    text_for, text_of_a_challenge,
};

const PURPOSES: [Purpose; 13] = [
    Purpose::IdentityOfADevice,
    Purpose::DigitsOfADevice,
    Purpose::Statement,
    Purpose::Act,
    Purpose::ChallengeOfTheRelay,
    Purpose::DeviceKeyInAPairing,
    Purpose::ApprovalKeyInAPairing,
    Purpose::ApprovingEndOfAPairing,
    Purpose::JoiningEndOfAPairing,
    Purpose::HandshakeOfAPairing,
    Purpose::HandshakeOfAChannel,
    Purpose::AskingEndOfAChannel,
    Purpose::AnsweringEndOfAChannel,
];

#[test]
fn no_text_of_one_purpose_begins_a_text_of_another() {
    for one in PURPOSES {
        for other in PURPOSES {
            let begins = text_for(one, b"").starts_with(&text_for(other, b""));
            assert_eq!(begins, one == other, "{one:?} and {other:?}");
        }
    }
}

#[test]
fn a_signature_holds_for_its_text_and_its_key_alone() {
    let (one, other) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let signature = one.signs_with_the_device_key(b"text");
    assert!(one.card.keys().device().signed(b"text", &signature));
    assert!(!one.card.keys().device().signed(b"texts", &signature));
    assert!(!one.card.keys().approval().signed(b"text", &signature));
    assert!(!other.card.keys().device().signed(b"text", &signature));
}

#[test]
fn the_answer_to_a_challenge_verifies_with_the_device_key_alone_and_for_one_connection() {
    let device = Device::new(1, "집 맥북");
    let connection = Connection {
        group: GroupId::from_bytes([1; 32]),
        device: device.id(),
        kind: ConnectionKind::Holder,
    };
    let text = text_of_a_challenge(&[7; 32], &connection);
    let answer = device.signs_with_the_device_key(&text);
    assert!(device.card.keys().device().signed(&text, &answer));
    assert!(!device.card.keys().approval().signed(&text, &answer));

    let of_another_challenge = text_of_a_challenge(&[8; 32], &connection);
    let of_a_viewer = text_of_a_challenge(
        &[7; 32],
        &Connection {
            kind: ConnectionKind::Viewer,
            ..connection
        },
    );
    let of_another_group = text_of_a_challenge(
        &[7; 32],
        &Connection {
            group: GroupId::from_bytes([2; 32]),
            ..connection
        },
    );
    for other in [of_another_challenge, of_a_viewer, of_another_group] {
        assert!(!device.card.keys().device().signed(&other, &answer));
    }
}

#[test]
fn a_device_shows_twenty_digits_in_five_parts_that_each_of_its_keys_changes() {
    let device = Device::new(1, "집 맥북");
    let keys = device.card.keys();
    let digits = keys.digits();
    let parts = digits.split(' ').collect::<Vec<_>>();
    assert_eq!(parts.len(), 5);
    for part in parts {
        assert_eq!(part.len(), 4);
        assert!(part.bytes().all(|byte| byte.is_ascii_digit()), "{digits}");
    }

    let other = Device::new(2, "집 맥북");
    let others = [
        Keys::new(
            *other.card.keys().device(),
            *keys.approval(),
            *keys.channel(),
        ),
        Keys::new(
            *keys.device(),
            *other.card.keys().approval(),
            *keys.channel(),
        ),
        Keys::new(
            *keys.device(),
            *keys.approval(),
            *other.card.keys().channel(),
        ),
    ]
    .map(Result::unwrap);
    for changed in others {
        assert_ne!(changed.digits(), digits);
        assert_ne!(changed.identity(), keys.identity());
        assert!(changed.shares_a_key_with(keys));
    }
    assert!(!other.card.keys().shares_a_key_with(keys));
    assert_eq!(Device::new(1, "다른 이름").card.keys().digits(), digits);
}

#[test]
fn the_identity_of_a_device_is_the_digest_of_its_three_keys() {
    let keys = *Device::new(1, "집 맥북").card.keys();
    assert_eq!(
        keys.identity().bytes(),
        &digest_for(Purpose::IdentityOfADevice, &keys.to_bytes())
    );
}

#[test]
fn bytes_that_are_no_point_are_no_key_and_one_key_does_not_serve_two_uses() {
    assert!(matches!(
        SigningKey::from_bytes([4; 65]),
        Err(Unreadable::NotAKey(_))
    ));
    let key = public_part(&p256::ecdsa::SigningKey::from_slice(&[1; 32]).unwrap());
    assert!(matches!(
        Keys::new(key, key, ChannelKey::from_bytes([1; 32])),
        Err(Unreadable::OneKeyForTwoUses)
    ));
}
