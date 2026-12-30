#![cfg(test)]

use hanji_protocol::closing::Reason;
use hanji_protocol::fault::Fault;
use hanji_protocol::numbers::{RequestNumber, Room, Size};
use hanji_protocol::purpose::Purpose;
use hanji_protocol::tabs::{ChangeTabs, Command, MOST_ARGUMENTS_OF_A_COMMAND, Opening, TabChange};
use hanji_protocol::viewer::FromViewer;

use crate::samples::{message, reports, what_an_attached_viewer_sends, without_its_length};

fn every_message() -> Vec<(Purpose, Vec<u8>)> {
    let attached = what_an_attached_viewer_sends()
        .into_iter()
        .map(|(_, kind, body)| (Purpose::Attach, message(kind, body)));
    let reporting = reports()
        .into_iter()
        .map(|(_, kind, body)| (Purpose::Report, message(kind, body)));
    attached
        .chain(reporting)
        .map(|(purpose, bytes)| (purpose, without_its_length(&bytes).to_vec()))
        .collect()
}

#[test]
fn a_kind_that_the_version_does_not_have_is_malformed() {
    for kind in [0, 1, 16, 33, 65, 66, 67, 97, 255] {
        let fault = FromViewer::read(&[kind], Purpose::Attach).unwrap_err();
        assert_eq!(fault, Fault::UnknownKind(kind));
        assert_eq!(fault.reason(), Reason::MessageMalformed);
    }
}

#[test]
fn a_version_knows_no_kind_that_a_later_one_brought() {
    let sent = [what_an_attached_viewer_sends(), reports()].concat();
    for (version, brought_later) in [
        (2, [14, 15].as_slice()),
        (3, &[15]),
        (4, &[15]),
        (5, &[]),
        (6, &[]),
    ] {
        for (message, kind, _) in &sent {
            let expected = if brought_later.contains(kind) {
                Err(Fault::UnknownKind(*kind))
            } else {
                Ok(message.clone())
            };
            assert_eq!(message.clone().under(version), expected);
        }
    }
}

#[test]
fn a_body_that_ends_early_is_malformed_wherever_it_ends() {
    for (purpose, message) in every_message() {
        for end in 1..message.len() {
            let fault = FromViewer::read(&message[..end], purpose).unwrap_err();
            assert!(matches!(fault, Fault::Body(_)), "{message:?} to {end}");
            assert_eq!(fault.reason(), Reason::MessageMalformed);
        }
    }
}

#[test]
fn bytes_after_the_last_field_are_malformed() {
    for (purpose, message) in every_message() {
        let longer = [message.as_slice(), &[0, 0]].concat();
        let fault = FromViewer::read(&longer, purpose).unwrap_err();
        assert_eq!(fault, Fault::LeftOver(2));
        assert_eq!(fault.reason(), Reason::MessageMalformed);
    }
}

#[test]
fn a_changed_byte_gives_another_message_or_a_malformed_one() {
    for (purpose, message) in every_message() {
        for place in 0..message.len() {
            for byte in 0..=u8::MAX {
                let mut changed = message.clone();
                changed[place] = byte;
                if let Err(fault) = FromViewer::read(&changed, purpose) {
                    assert_eq!(fault.reason(), Reason::MessageMalformed);
                }
            }
        }
    }
}

fn opening_with(arguments: usize) -> Vec<u8> {
    let start = Command {
        program: "agent".to_owned(),
        arguments: vec![String::new(); arguments],
    };
    let room = Room {
        size: Size {
            columns: 80,
            rows: 24,
        },
        width_of_a_cell: 8,
        height_of_a_cell: 16,
    };
    let opening = FromViewer::ChangeTabs(ChangeTabs {
        request: RequestNumber(1),
        change: TabChange::Open(Opening {
            folder: "/".to_owned(),
            start,
            resume: None,
            room,
            only_when_there_is_none: false,
        }),
    });
    without_its_length(&opening.to_bytes().unwrap()).to_vec()
}

#[test]
fn a_command_with_more_arguments_than_it_may_have_is_malformed() {
    let most = opening_with(MOST_ARGUMENTS_OF_A_COMMAND);
    assert!(FromViewer::read(&most, Purpose::Attach).is_ok());
    let one_more = opening_with(MOST_ARGUMENTS_OF_A_COMMAND + 1);
    let fault = FromViewer::read(&one_more, Purpose::Attach).unwrap_err();
    assert_eq!(fault, Fault::TooManyArguments(1_025));
    assert_eq!(fault.reason(), Reason::MessageMalformed);
}

#[test]
fn a_count_that_names_more_than_the_body_holds_is_malformed() {
    let shows_without_end = b"\x04\x07\xFF\xFF\xFF\xFF\x0F";
    let fault = FromViewer::read(shows_without_end, Purpose::Attach).unwrap_err();
    assert!(matches!(fault, Fault::Body(_)));
}
