use hanji_channel::Message;

use crate::fault::{Fault, demand};

pub fn read_a_message(bytes: &[u8]) -> Result<(), Fault> {
    let Ok(message) = Message::read(bytes) else {
        return Ok(());
    };
    let written = message.to_bytes();
    match message {
        Message::RequestOfAnotherVersion { .. } => demand(
            bytes.starts_with(&written),
            "a request of another version begins with the bytes that are written for it",
        ),
        Message::Request(_)
        | Message::Answer(_)
        | Message::Frame(_)
        | Message::Refused(..)
        | Message::NotOpen(_) => demand(
            written == bytes,
            "a message that is written again has the bytes that were read",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::read_a_message;
    use hanji_channel::{Call, Carried, ChannelNumber, EarlyRefusal, Message, Request};
    use hanji_trust::{DeviceId, GroupId};

    const NUMBER: ChannelNumber = ChannelNumber::from_bytes([1; 16]);

    fn carried() -> Carried {
        Carried {
            number: NUMBER,
            content: b"content".to_vec(),
        }
    }

    #[test]
    fn a_message_of_each_kind_passes() {
        let request = Request {
            call: Call {
                number: NUMBER,
                group: GroupId::from_bytes([2; 32]),
                asking: DeviceId::from_bytes([3; 32]),
                answering: DeviceId::from_bytes([4; 32]),
            },
            handshake: b"handshake".to_vec(),
        };
        let another_version = EarlyRefusal::VersionNotSupported {
            version_of_the_holder: 2,
        };
        for message in [
            Message::Request(request),
            Message::Answer(carried()),
            Message::Frame(carried()),
            Message::Refused(NUMBER, another_version),
            Message::Refused(NUMBER, EarlyRefusal::TooManyOpenings),
            Message::NotOpen(NUMBER),
        ] {
            let bytes = message.to_bytes();
            assert!(Message::read(&bytes).is_ok(), "{message:?}");
            assert!(read_a_message(&bytes).is_ok(), "{message:?}");
        }
    }

    #[test]
    fn a_request_of_another_version_passes_with_whatever_follows_its_version() {
        let message = Message::RequestOfAnotherVersion {
            number: NUMBER,
            version: 2,
        };
        let bytes = [message.to_bytes().as_slice(), b"of a later version"].concat();
        assert!(Message::read(&bytes).is_ok_and(|read| read == message));
        assert!(read_a_message(&bytes).is_ok());
    }

    #[test]
    fn bytes_that_are_no_message_pass() {
        for bytes in [b"".as_slice(), &[3; 16], &[0; 17], &[4; 18], &[5; 18]] {
            assert!(Message::read(bytes).is_err(), "{bytes:?}");
            assert!(read_a_message(bytes).is_ok(), "{bytes:?}");
        }
    }
}
