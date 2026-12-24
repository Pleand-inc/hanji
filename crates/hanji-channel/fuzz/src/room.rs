use hanji_channel::RoomMessage;

use crate::fault::{Fault, demand};

pub fn read_a_message_of_a_room(bytes: &[u8]) -> Result<(), Fault> {
    let Ok(message) = RoomMessage::read(bytes) else {
        return Ok(());
    };
    demand(
        message.to_bytes() == bytes,
        "a message of a room that is written again has the bytes that were read",
    )
}

#[cfg(test)]
mod tests {
    use super::read_a_message_of_a_room;
    use hanji_channel::{PairingEnd, RoomMessage};

    #[test]
    fn a_message_of_each_kind_passes() {
        for message in [
            RoomMessage::Exchange(vec![7; 33]),
            RoomMessage::Handshake(b"handshake".to_vec()),
            RoomMessage::Sealed(b"sealed".to_vec()),
            RoomMessage::Ended(PairingEnd::CodeExpired),
        ] {
            let bytes = message.to_bytes();
            assert!(RoomMessage::read(&bytes).is_ok(), "{bytes:?}");
            assert!(read_a_message_of_a_room(&bytes).is_ok(), "{bytes:?}");
        }
    }

    #[test]
    fn bytes_that_are_no_message_pass() {
        for bytes in [&[][..], &[0], &[4], &[4, 10], &[4, 1, 1], &[5]] {
            assert!(RoomMessage::read(bytes).is_err(), "{bytes:?}");
            assert!(read_a_message_of_a_room(bytes).is_ok(), "{bytes:?}");
        }
    }
}
