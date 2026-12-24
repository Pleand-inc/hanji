#![cfg(test)]

use hanji_protocol::closing::{Closing, Reason, SpokenByTheHolder};
use hanji_protocol::fault::{Fault, NotWritten};
use hanji_protocol::first::{
    FirstAnswer, FirstFault, FirstMessage, HolderNumber, MOST_BYTES_OF_A_FIRST_MESSAGE,
};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::versions::Versions;

use crate::samples::{input, message, without_its_length};

const FIRST_MESSAGE: &[u8] = b"\x11\x00\x00\x00\x01hanji\x01\x00\x02\x01\x01\x051.4.0";
const FIRST_ANSWER: &[u8] = b"\x19\x00\x00\x00\x21\x02\x01ABCDEFGHIJKLMNOP\x051.5.0";
const NO_COMMON_VERSION: &[u8] =
    b"\x14\x00\x00\x00\x2C\x01\x00\x00\x00\x00\x00\x00\x00\x00\x02\x00\x03\x01\x051.5.0";
const HANDED_OVER: &[u8] = b"\x0A\x00\x00\x00\x2C\x08\x05\x01\x00\x00\x00\x00\x00\x00";

fn first_message(purpose: Purpose) -> FirstMessage {
    FirstMessage {
        versions: Versions {
            lowest: 1,
            highest: 0x0102,
        },
        purpose,
        version_of_the_program: "1.4.0".to_owned(),
    }
}

#[test]
fn the_first_message_has_the_bytes_that_are_kept_here() {
    let first = first_message(Purpose::Attach);
    assert_eq!(first.to_bytes().unwrap(), FIRST_MESSAGE);
    assert_eq!(
        FirstMessage::at_the_start(FIRST_MESSAGE),
        Ok(Some((first, [].as_slice())))
    );
}

#[test]
fn each_purpose_has_its_byte() {
    for (purpose, byte) in [
        (Purpose::Attach, 1),
        (Purpose::TakeOver, 2),
        (Purpose::Report, 3),
    ] {
        let first = first_message(purpose);
        let bytes = first.to_bytes().unwrap();
        assert_eq!(bytes[14], byte);
        assert_eq!(
            FirstMessage::at_the_start(&bytes),
            Ok(Some((first, [].as_slice())))
        );
    }
}

#[test]
fn what_follows_the_first_message_is_left_for_the_next_read() {
    let next = input(b"a").to_bytes().unwrap();
    let buffer = [FIRST_MESSAGE, &next].concat();
    let (_, rest) = FirstMessage::at_the_start(&buffer).unwrap().unwrap();
    assert_eq!(rest, next);
}

#[test]
fn the_first_answer_has_the_bytes_that_are_kept_here() {
    let answer = FromHolder::FirstAnswer(FirstAnswer {
        agreed_version: 0x0102,
        number_of_the_holder: HolderNumber(*b"ABCDEFGHIJKLMNOP"),
        version_of_the_holder: "1.5.0".to_owned(),
    });
    assert_eq!(answer.to_bytes().unwrap(), FIRST_ANSWER);
    assert_eq!(
        FromHolder::read(without_its_length(FIRST_ANSWER)),
        Ok(answer)
    );
}

#[test]
fn a_closing_has_the_bytes_that_are_kept_here() {
    for (reason, handled_messages, bytes) in [
        (
            Reason::VersionNotCommon(SpokenByTheHolder {
                versions: Versions {
                    lowest: 2,
                    highest: 0x0103,
                },
                version_of_the_holder: "1.5.0".to_owned(),
            }),
            0,
            NO_COMMON_VERSION,
        ),
        (Reason::HandedOver, 0x0105, HANDED_OVER),
    ] {
        let closing = FromHolder::Closing(Closing {
            reason,
            handled_messages,
        });
        assert_eq!(closing.to_bytes().unwrap(), bytes);
        assert_eq!(FromHolder::read(without_its_length(bytes)), Ok(closing));
    }
}

#[test]
fn each_reason_of_a_closing_has_its_byte_and_its_name() {
    for (reason, byte, name) in [
        (Reason::MessageSize, 2, "message-size"),
        (Reason::MessageMalformed, 3, "message-malformed"),
        (Reason::TooManyRequests, 4, "too-many-requests"),
        (Reason::ViewerSilent, 5, "viewer-silent"),
        (Reason::TooManyViewers, 6, "too-many-viewers"),
        (Reason::OnlyOnThisComputer, 7, "only-on-this-computer"),
        (Reason::HandedOver, 8, "handed-over"),
        (Reason::NewVersionMissing, 9, "new-version-missing"),
        (Reason::StateNotRead, 10, "state-not-read"),
        (Reason::TrialFailed, 11, "trial-failed"),
        (Reason::StateNotWritten, 12, "state-not-written"),
        (Reason::HandoverTimedOut, 13, "handover-timed-out"),
        (Reason::Busy, 14, "busy"),
        (Reason::NoMemory, 15, "no-memory"),
    ] {
        assert_eq!(reason.to_string(), name);
        let closing = FromHolder::Closing(Closing {
            reason,
            handled_messages: 0,
        });
        let bytes = message(44, &[byte, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(closing.to_bytes().unwrap(), bytes);
        assert_eq!(FromHolder::read(without_its_length(&bytes)), Ok(closing));
    }
}

#[test]
fn a_reason_of_a_later_version_is_read_with_whatever_follows_it() {
    assert_eq!(
        FromHolder::read(b"\x2C\xC8\x02\x00\x00\x00\x00\x00\x00\x00more"),
        Ok(FromHolder::Closing(Closing {
            reason: Reason::OfALaterVersion(200),
            handled_messages: 2,
        }))
    );
}

#[test]
fn a_known_reason_with_bytes_after_it_is_a_fault() {
    assert_eq!(
        FromHolder::read(b"\x2C\x08\x02\x00\x00\x00\x00\x00\x00\x00more"),
        Err(Fault::LeftOver(4))
    );
}

#[test]
fn the_highest_version_that_both_speak_is_agreed() {
    let holder = Versions {
        lowest: 2,
        highest: 3,
    };
    for (lowest, highest, agreed) in [
        (1, 2, Some(2)),
        (1, 1, None),
        (4, 4, None),
        (3, 9, Some(3)),
        (1, 9, Some(3)),
    ] {
        let viewer = Versions { lowest, highest };
        assert_eq!(holder.highest_common_with(viewer), agreed, "{viewer:?}");
        assert_eq!(viewer.highest_common_with(holder), agreed, "{viewer:?}");
    }
}

#[test]
fn bytes_that_do_not_name_hanji_are_told_apart_at_the_first_wrong_one() {
    for (place, bytes) in [
        (4, b"GET / HTTP/1.1".as_slice()),
        (4, b"\x11\x00\x00\x00\x02hanji"),
        (5, b"\x11\x00\x00\x00\x01Hanji"),
        (9, b"\x11\x00\x00\x00\x01hanjo"),
    ] {
        assert_eq!(FirstMessage::at_the_start(&bytes[..place]), Ok(None));
        assert_eq!(
            FirstMessage::at_the_start(&bytes[..=place]),
            Err(FirstFault::NotHanji)
        );
    }
}

#[test]
fn a_message_that_ends_within_the_name_does_not_name_hanji() {
    assert_eq!(
        FirstMessage::at_the_start(b"\x05\x00\x00\x00\x01hanji"),
        Err(FirstFault::NotHanji)
    );
    assert_eq!(
        FirstMessage::at_the_start(b"\x06\x00\x00\x00\x01hanji"),
        Err(FirstFault::Faulty(Fault::CutShort))
    );
}

#[test]
fn the_start_of_a_first_message_is_no_message_yet() {
    for end in 0..FIRST_MESSAGE.len() {
        assert_eq!(
            FirstMessage::at_the_start(&FIRST_MESSAGE[..end]),
            Ok(None),
            "{end} bytes"
        );
    }
}

#[test]
fn a_first_message_that_names_hanji_and_is_faulty_tells_its_fault() {
    for (bytes, fault) in [
        (
            b"\xFF\xFF\xFF\xFF\x01hanji".as_slice(),
            Fault::Size(u32::MAX),
        ),
        (b"\x00\x00\x00\x00\x01hanji", Fault::Size(0)),
        (
            b"\x0C\x00\x00\x00\x01hanji\x02\x00\x01\x00\x01\x00",
            Fault::LowestAboveHighest,
        ),
        (
            b"\x0C\x00\x00\x00\x01hanji\x01\x00\x01\x00\x04\x00",
            Fault::NotAValue(4),
        ),
        (
            b"\x0C\x00\x00\x00\x01hanji\x01\x00\x01\x00\x01\x01",
            Fault::CutShort,
        ),
        (
            b"\x0D\x00\x00\x00\x01hanji\x01\x00\x01\x00\x01\x00x",
            Fault::LeftOver(1),
        ),
    ] {
        assert_eq!(
            FirstMessage::at_the_start(bytes),
            Err(FirstFault::Faulty(fault))
        );
    }
}

#[test]
fn a_version_that_is_no_text_is_a_fault() {
    let bytes = b"\x0D\x00\x00\x00\x01hanji\x01\x00\x01\x00\x01\x01\xFF";
    assert!(matches!(
        FirstMessage::at_the_start(bytes),
        Err(FirstFault::Faulty(Fault::NotText(_)))
    ));
}

#[test]
fn a_first_message_longer_than_its_form_is_refused_before_it_arrives() {
    let length = u32::try_from(MOST_BYTES_OF_A_FIRST_MESSAGE).unwrap();
    let start_of = |length: u32| [length.to_le_bytes().as_slice(), b"\x01hanji"].concat();
    assert_eq!(FirstMessage::at_the_start(&start_of(length)), Ok(None));
    assert_eq!(
        FirstMessage::at_the_start(&start_of(length + 1)),
        Err(FirstFault::Faulty(Fault::LeftOver(1)))
    );
}

#[test]
fn a_version_has_255_bytes_at_most() {
    let with_a_version_of = |count: usize| FirstMessage {
        version_of_the_program: "1".repeat(count),
        ..first_message(Purpose::Attach)
    };
    let longest = with_a_version_of(255);
    let bytes = longest.to_bytes().unwrap();
    assert_eq!(bytes.len(), 4 + MOST_BYTES_OF_A_FIRST_MESSAGE);
    assert_eq!(
        FirstMessage::at_the_start(&bytes),
        Ok(Some((longest, [].as_slice())))
    );
    assert_eq!(
        with_a_version_of(256).to_bytes(),
        Err(NotWritten::VersionTooLong(256))
    );
}
