use hanji_holder::carrier::FromTheRelay;

use crate::fault::{Fault, demand};

const CHALLENGE: [u8; 2] = [0, 6];
const PROVEN: [u8; 2] = [0, 8];
const ROOM_OPENED: [u8; 2] = [0, 10];

fn written_again(told: &FromTheRelay) -> Vec<u8> {
    match told {
        FromTheRelay::Challenge(challenge) => [CHALLENGE.as_slice(), challenge].concat(),
        FromTheRelay::Taken => [PROVEN.as_slice(), &[1]].concat(),
        FromTheRelay::BringTheStatements => [PROVEN.as_slice(), &[0]].concat(),
        FromTheRelay::RoomOpened(room) => [
            ROOM_OPENED.as_slice(),
            room.digits.as_bytes(),
            room.ticket.as_ref().map_or(&[], |ticket| ticket.as_slice()),
        ]
        .concat(),
        FromTheRelay::NoRoomIsFree => ROOM_OPENED.to_vec(),
    }
}

pub fn hear_the_relay(bytes: &[u8]) -> Result<(), Fault> {
    let Ok(told) = FromTheRelay::read(bytes) else {
        return Ok(());
    };
    demand(
        written_again(&told) == bytes,
        "a message of the relay that is written again has the bytes that were read",
    )
}

#[cfg(test)]
mod tests {
    use super::hear_the_relay;
    use hanji_holder::carrier::FromTheRelay;

    #[test]
    fn a_message_of_each_kind_passes() {
        let challenge = [[0, 6].as_slice(), &[7; 32]].concat();
        let room = [b"\0\x0A0412".as_slice(), &[5; 32]].concat();
        for bytes in [
            challenge.as_slice(),
            &[0, 8, 0],
            &[0, 8, 1],
            &room,
            &[0, 10],
        ] {
            assert!(FromTheRelay::read(bytes).is_ok(), "{bytes:?}");
            if let Err(fault) = hear_the_relay(bytes) {
                panic!("{bytes:?}: {fault}");
            }
        }
    }

    #[test]
    fn bytes_that_are_no_message_pass() {
        let room_of_letters = [b"\0\x0Aabcd".as_slice(), &[5; 32]].concat();
        for bytes in [
            &[][..],
            &[0],
            &[0, 6, 1],
            &[0, 8, 2],
            &[0, 8, 1, 1],
            &[1, 8, 1],
            &room_of_letters,
        ] {
            assert!(FromTheRelay::read(bytes).is_err(), "{bytes:?}");
            assert!(hear_the_relay(bytes).is_ok(), "{bytes:?}");
        }
    }
}
