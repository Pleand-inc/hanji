#![cfg(test)]

use crate::world::two_computers;
use hanji_channel::{
    Call, Carried, ChannelNumber, EarlyRefusal, Envelope, MOST_BYTES_OF_A_SEALED_FRAME,
    MOST_BYTES_OF_AN_ENVELOPE, Message, Request, Strays, VERSION, refusal_of_another_version,
};
use hanji_trust::{DeviceId, GroupId};

const NUMBER: ChannelNumber = ChannelNumber::from_bytes([4; 16]);

fn call() -> Call {
    Call {
        number: NUMBER,
        group: GroupId::from_bytes([1; 32]),
        asking: DeviceId::from_bytes([2; 32]),
        answering: DeviceId::from_bytes([3; 32]),
    }
}

#[test]
fn a_message_of_a_channel_is_read_as_it_was_written() {
    let carried = Carried {
        number: NUMBER,
        content: b"content".to_vec(),
    };
    let messages = [
        Message::Request(Request {
            call: call(),
            handshake: b"handshake".to_vec(),
        }),
        Message::RequestOfAnotherVersion {
            number: NUMBER,
            version: VERSION + 1,
        },
        Message::Answer(carried.clone()),
        Message::Frame(carried),
        Message::Refused(
            NUMBER,
            EarlyRefusal::VersionNotSupported {
                version_of_the_holder: 7,
            },
        ),
        Message::Refused(NUMBER, EarlyRefusal::TooManyOpenings),
        Message::NotOpen(NUMBER),
    ];
    for message in messages {
        assert_eq!(Message::read(&message.to_bytes()).unwrap(), message);
        assert_eq!(message.number(), NUMBER);
    }
}

#[test]
fn bytes_that_are_no_message_are_refused() {
    let not_open = Message::NotOpen(NUMBER).to_bytes();
    let too_many = Message::Refused(NUMBER, EarlyRefusal::TooManyOpenings).to_bytes();
    let of_an_unknown_kind = [vec![9], not_open[1..].to_vec()].concat();
    for bytes in [
        &[][..],
        &not_open[..16],
        &[not_open.as_slice(), &[0]].concat(),
        &[too_many.as_slice(), &[0]].concat(),
        &too_many[..too_many.len() - 1],
        &of_an_unknown_kind,
    ] {
        assert!(Message::read(bytes).is_err(), "{bytes:?}");
    }
}

#[test]
fn a_request_of_a_later_version_is_known_by_its_version_alone() {
    let later = [&[1][..], &[4; 16], &[0, 9], b"whatever it holds"].concat();
    assert_eq!(
        Message::read(&later).unwrap(),
        Message::RequestOfAnotherVersion {
            number: NUMBER,
            version: 9,
        }
    );
    assert_eq!(
        Message::read(&refusal_of_another_version(NUMBER)).unwrap(),
        Message::Refused(
            NUMBER,
            EarlyRefusal::VersionNotSupported {
                version_of_the_holder: VERSION,
            }
        )
    );
}

#[test]
fn an_envelope_is_read_as_it_was_written() {
    let device = DeviceId::from_bytes([2; 32]);
    for envelope in [
        Envelope::ToAMember(device, b"content".to_vec()),
        Envelope::FromAMember(device, b"content".to_vec()),
        Envelope::NotConnected(device),
        Envelope::Statements(b"statements".to_vec()),
        Envelope::Ping(b"ping".to_vec()),
    ] {
        assert_eq!(Envelope::read(&envelope.to_bytes()).unwrap(), envelope);
    }
    assert!(Envelope::read(&[0]).is_err());
    assert!(Envelope::read(&[0, 9]).is_err());
}

#[test]
fn the_longest_frame_and_one_a_byte_longer_fit_into_an_envelope() {
    let of_a_length = |length| {
        let frame = Message::Frame(Carried {
            number: NUMBER,
            content: vec![0; length],
        });
        Envelope::ToAMember(DeviceId::from_bytes([2; 32]), frame.to_bytes()).to_bytes()
    };
    let longest = of_a_length(MOST_BYTES_OF_A_SEALED_FRAME);
    assert!(longest.len() - MOST_BYTES_OF_A_SEALED_FRAME <= 64);
    assert!(Envelope::read(&of_a_length(MOST_BYTES_OF_A_SEALED_FRAME + 1)).is_ok());
    assert!(matches!(
        Envelope::read(&vec![0; MOST_BYTES_OF_AN_ENVELOPE + 1]),
        Err(hanji_trust::bytes::Unreadable::TooLong)
    ));
}

#[test]
fn a_member_is_told_at_most_once_a_second_that_its_channel_is_not_open() {
    let computers = two_computers();
    let (one, other) = (computers.laptop.id(), computers.office.id());
    let mut strays = Strays::none();
    let told = Some(Message::NotOpen(NUMBER).to_bytes());
    assert_eq!(strays.answer_to_a_member(one, (NUMBER, 5_000)), told);
    assert_eq!(strays.answer_to_a_member(one, (NUMBER, 5_999)), None);
    assert_eq!(strays.answer_to_a_member(other, (NUMBER, 5_999)), told);
    assert_eq!(strays.answer_to_a_member(one, (NUMBER, 6_000)), told);
}
