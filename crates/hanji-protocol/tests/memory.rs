#![cfg(test)]

use std::alloc::System;

use cap::Cap;
use hanji_protocol::fault::Fault;
use hanji_protocol::frame::MOST_BYTES_OF_A_MESSAGE;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::tabs::MOST_ARGUMENTS_OF_A_COMMAND;
use hanji_protocol::trust::FromApp;
use hanji_protocol::viewer::{FromViewer, MOST_SHOWN};

#[global_allocator]
static SYSTEM: Cap<System> = Cap::new(System, usize::MAX);

const MOST_BYTES_BESIDE_WHAT_CAME: usize = 65_536;
const BYTES_BESIDE_THE_THINGS_OF_A_MESSAGE: usize = 32;
const BYTES_THAT_CAME: usize = 600_000;
const BYTES_THAT_ARE_NAMED: usize = 1_000_000;

const SHOW: &[u8] = b"\x04\x07";
const SHOWN: &[u8] = b"\x01\x50\x18\x08\x10\x00";
const OPEN: &[u8] = b"\x02\x07\x00\x01/";
const ROOM_AND_CONDITION: &[u8] = b"\x50\x18\x08\x10\x00";
const INPUT: &[u8] = b"\x07\x03\x00\x01";
const STATEMENTS: &[u8] = b"\x45mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm";

fn counted(count: usize, thing: &[u8]) -> Vec<u8> {
    [named(count), thing.repeat(count)].concat()
}

fn named(mut count: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    while count >= 128 {
        bytes.push(u8::try_from(count % 128).unwrap() | 128);
        count /= 128;
    }
    bytes.push(u8::try_from(count).unwrap());
    bytes
}

fn opening(arguments: usize) -> Vec<u8> {
    let command = [b"\x01a", counted(arguments, b"\x00").as_slice()].concat();
    [OPEN, &command, &[1], &command, ROOM_AND_CONDITION].concat()
}

fn naming_more_than_came(start: &[u8]) -> Vec<u8> {
    let came = vec![b'x'; BYTES_THAT_CAME];
    [start, &named(BYTES_THAT_ARE_NAMED), &came].concat()
}

fn within_the_bound<Told>(
    message: &[u8],
    read: impl FnOnce(&[u8]) -> Result<Told, Fault>,
) -> Result<Told, Fault> {
    let bound = message.len() + MOST_BYTES_BESIDE_WHAT_CAME;
    SYSTEM.set_limit(SYSTEM.allocated() + bound).unwrap();
    let told = read(message);
    SYSTEM.set_limit(usize::MAX).unwrap();
    told
}

fn by_a_viewer(message: &[u8]) -> Result<FromViewer, Fault> {
    within_the_bound(message, |bytes| FromViewer::read(bytes, Purpose::Attach))
}

fn a_show_of_too_many_terminals_is_still_told_as_one() {
    let most = (MOST_BYTES_OF_A_MESSAGE - BYTES_BESIDE_THE_THINGS_OF_A_MESSAGE) / SHOWN.len();
    for count in [MOST_SHOWN + 1, 20_000, most] {
        let told = by_a_viewer(&[SHOW, &counted(count, SHOWN)].concat());
        let Ok(FromViewer::Show(show)) = told else {
            panic!("{told:?}");
        };
        assert!(show.terminals.len() > MOST_SHOWN, "{count}");
    }
}

fn two_commands_of_the_most_arguments_are_read_and_longer_ones_refused() {
    assert!(by_a_viewer(&opening(MOST_ARGUMENTS_OF_A_COMMAND)).is_ok());
    let most = (MOST_BYTES_OF_A_MESSAGE - BYTES_BESIDE_THE_THINGS_OF_A_MESSAGE) / 2;
    for count in [MOST_ARGUMENTS_OF_A_COMMAND + 1, most] {
        let fault = by_a_viewer(&opening(count)).unwrap_err();
        assert_eq!(fault, Fault::TooManyArguments(count));
    }
}

fn bytes_that_did_not_come_take_no_room() {
    let input = by_a_viewer(&naming_more_than_came(INPUT));
    assert!(matches!(input, Err(Fault::Body(_))));
    let statements = within_the_bound(&naming_more_than_came(STATEMENTS), FromApp::read);
    assert!(matches!(statements, Err(Fault::Body(_))));
}

#[test]
fn a_message_takes_no_more_memory_than_its_bytes_and_64_kib() {
    a_show_of_too_many_terminals_is_still_told_as_one();
    two_commands_of_the_most_arguments_are_read_and_longer_ones_refused();
    bytes_that_did_not_come_take_no_room();
}
