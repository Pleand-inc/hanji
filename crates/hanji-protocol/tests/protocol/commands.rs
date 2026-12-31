#![cfg(test)]

use hanji_protocol::command::{DeviceCommand, ToCommand, WayToJoin};
use hanji_protocol::fault::Fault;

use crate::samples::{message, without_its_length};

#[test]
fn each_command_has_its_bytes_and_is_read_from_them() {
    let join = |stays_closed, is_of_an_organization| {
        let way = WayToJoin {
            stays_closed,
            is_of_an_organization,
        };
        DeviceCommand::Join("4821".to_owned(), way)
    };
    for (command, body) in [
        (DeviceCommand::List, vec![0]),
        (DeviceCommand::CreateGroup, vec![1]),
        (DeviceCommand::Add, vec![2]),
        (join(false, false), b"\x03\x044821\x00\x00".to_vec()),
        (join(true, false), b"\x03\x044821\x01\x00".to_vec()),
        (join(false, true), b"\x03\x044821\x00\x01".to_vec()),
        (DeviceCommand::TurnOn, vec![4]),
        (DeviceCommand::TurnOff, vec![5]),
        (
            DeviceCommand::Reset {
                loses_its_groups: true,
            },
            vec![6, 1],
        ),
    ] {
        let bytes = message(113, &body);
        assert_eq!(command.to_bytes().unwrap(), bytes, "{command:?}");
        assert_eq!(DeviceCommand::read(without_its_length(&bytes)), Ok(command));
    }
}

#[test]
fn each_message_to_a_command_has_its_bytes_and_is_read_from_them() {
    for (told, kind, body) in [
        (ToCommand::Line("ab".to_owned()), 121, b"\x02ab".to_vec()),
        (ToCommand::Problem("c".to_owned()), 122, b"\x01c".to_vec()),
        (ToCommand::End(1), 123, vec![1]),
    ] {
        let bytes = message(kind, &body);
        assert_eq!(told.to_bytes().unwrap(), bytes, "{told:?}");
        assert_eq!(ToCommand::read(without_its_length(&bytes)), Ok(told));
    }
}

#[test]
fn what_the_other_end_sends_is_no_command() {
    let end = message(123, &[1]);
    assert_eq!(
        DeviceCommand::read(without_its_length(&end)),
        Err(Fault::UnknownKind(123))
    );
    let command = message(113, &[0]);
    assert_eq!(
        ToCommand::read(without_its_length(&command)),
        Err(Fault::UnknownKind(113))
    );
}
