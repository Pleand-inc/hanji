use hanji_holder::carrier::{
    FromTheRelay, Room, answer_to_a_challenge, every_statement_was_given, request_for_a_room,
};
use hanji_trust::{ChannelKey, Keys, Signature, SigningKey};

const ONE_POINT: &str = "046b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c2964fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5";
const ANOTHER_POINT: &str = "047cf27b188d034f7e8a52380304b51ac3c08969e277f21b35a60b48fc4766997807775510db8ed040293d9ac69f7430dbba7dade63ce982299e04b79d227873d1";

fn bytes_of(hexadecimal: &str) -> [u8; 65] {
    let (pairs, _) = hexadecimal.as_bytes().as_chunks::<2>();
    let bytes = pairs
        .iter()
        .map(|pair| u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect::<Vec<_>>();
    bytes.try_into().unwrap()
}

#[test]
fn the_answer_to_a_challenge_holds_the_three_keys_and_then_the_signature() {
    let (device, approval) = (bytes_of(ONE_POINT), bytes_of(ANOTHER_POINT));
    let own = Keys::new(
        SigningKey::from_bytes(device).unwrap(),
        SigningKey::from_bytes(approval).unwrap(),
        ChannelKey::from_bytes([3; 32]),
    )
    .unwrap();
    let expected = [[0, 7].as_slice(), &device, &approval, &[3; 32], &[5; 64]].concat();
    assert_eq!(
        answer_to_a_challenge(&own, &Signature::from_bytes([5; 64])),
        expected
    );
}

#[test]
fn a_member_says_that_its_statements_ended_and_asks_for_a_room_without_a_content() {
    assert_eq!(every_statement_was_given(), [0, 4]);
    assert_eq!(request_for_a_room(), [0, 9]);
}

#[test]
fn each_message_of_the_relay_about_the_proof_and_the_room_is_read() {
    let room = Room {
        digits: "0482".to_owned(),
        ticket: Some([7; 32]),
    };
    for (bytes, expected) in [
        (
            [[0, 6].as_slice(), &[9; 32]].concat(),
            FromTheRelay::Challenge([9; 32]),
        ),
        (vec![0, 8, 1], FromTheRelay::Taken),
        (vec![0, 8, 0], FromTheRelay::BringTheStatements),
        (
            [[0, 10].as_slice(), b"0482", &[7; 32]].concat(),
            FromTheRelay::RoomOpened(room),
        ),
        (vec![0, 10], FromTheRelay::NoRoomIsFree),
    ] {
        assert_eq!(FromTheRelay::read(&bytes).unwrap(), expected);
    }
}

#[test]
fn a_message_that_is_cut_goes_on_or_holds_another_value_is_not_read() {
    for faulty in [
        Vec::new(),
        vec![0],
        vec![0, 1],
        [[0, 6].as_slice(), &[9; 31]].concat(),
        [[0, 6].as_slice(), &[9; 33]].concat(),
        vec![0, 8],
        vec![0, 8, 2],
        vec![0, 8, 1, 0],
        [[0, 10].as_slice(), b"0482", &[7; 31]].concat(),
        [[0, 10].as_slice(), b"0482", &[7; 33]].concat(),
        [[0, 10].as_slice(), b"04x2", &[7; 32]].concat(),
    ] {
        assert!(FromTheRelay::read(&faulty).is_err(), "{faulty:?}");
    }
}
