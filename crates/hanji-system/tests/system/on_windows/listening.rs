#![cfg(test)]

use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::path::Path;
use std::thread;
use std::time::Duration;

use hanji_system::{Caller, Endpoint, Listener, Received, User, name_of_this_computer};

use super::console::wait_until;
use super::other_programs::{FILE, last_words, program, send_all};
use super::rights::{the_user_and_the_system, who_may_use_the_pipe};
use crate::room::Room;
use crate::waiting::becomes_readable;

const LONGER_THAN_AN_END_WITHOUT_A_FAREWELL: Duration = Duration::from_secs(1);

fn listener_at(place: &Path) -> Listener {
    Listener::open(place.to_owned(), User::of_this_program()).unwrap()
}

fn connected(place: &Path) -> (Endpoint, Endpoint) {
    let listener = listener_at(place);
    let calls = Endpoint::connect(place).unwrap();
    assert!(becomes_readable(&listener));
    let Caller::LetIn(called) = listener.next_caller().unwrap() else {
        panic!("the caller was not let in");
    };
    (calls, called)
}

fn pipe_named_at(place: &Path) -> String {
    let text = fs::read_to_string(place).unwrap();
    text.lines().next().unwrap().to_owned()
}

fn opened(pipe: &str) -> io::Result<File> {
    File::options().read(true).write(true).open(pipe)
}

fn received_to_the_end(endpoint: &mut Endpoint) -> Vec<u8> {
    let mut buffer = [0; 1_000];
    let mut all = Vec::new();
    loop {
        assert!(becomes_readable(endpoint));
        match endpoint.receive(&mut buffer).unwrap() {
            Received::Bytes(count) => all.extend_from_slice(&buffer[..count]),
            Received::NothingYet => {}
            Received::TheEnd => return all,
        }
    }
}

#[test]
fn a_caller_is_let_in_at_a_place_that_an_older_listener_left() {
    let room = Room::for_the_test("listener");
    let place = room.at("door");
    fs::write(&place, "").unwrap();
    let listener = listener_at(&place);
    assert!(matches!(listener.next_caller().unwrap(), Caller::Nobody));
    let mut calls = Endpoint::connect(&place).unwrap();
    assert!(becomes_readable(&listener));
    let Caller::LetIn(mut called) = listener.next_caller().unwrap() else {
        panic!("the caller was not let in");
    };
    assert_eq!(called.send(b"a").unwrap(), 1);
    assert!(becomes_readable(&calls));
    assert_eq!(calls.receive(&mut [0; 2]).unwrap(), Received::Bytes(1));
    listener.close();
    assert!(!place.exists());
}

#[test]
fn what_was_sent_before_an_end_left_arrives_before_the_end() {
    let room = Room::for_the_test("last-words");
    let sent = last_words();
    let one_that_calls_first = connected(&room.at("door"));
    let (stays, leaves) = connected(&room.at("door"));
    for (mut leaves, mut stays) in [one_that_calls_first, (leaves, stays)] {
        send_all(&mut leaves, &sent);
        drop(leaves);
        assert_eq!(received_to_the_end(&mut stays), sent);
    }
}

#[test]
fn what_was_sent_arrives_from_a_program_that_ends_once_it_has_sent() {
    let room = Room::for_the_test("last-words-of-a-program");
    let place = room.at("door");
    let listener = listener_at(&place);
    let mut leaves = program("sends_its_last_words")
        .env(FILE, &place)
        .spawn()
        .unwrap();
    assert!(becomes_readable(&listener));
    let Caller::LetIn(mut called) = listener.next_caller().unwrap() else {
        panic!("the caller was not let in");
    };
    thread::sleep(LONGER_THAN_AN_END_WITHOUT_A_FAREWELL);
    assert_eq!(received_to_the_end(&mut called), last_words());
    assert!(leaves.wait().unwrap().success());
}

#[test]
fn the_rights_of_the_pipe_name_its_user_and_the_system_and_nobody_else() {
    let room = Room::for_the_test("rights-of-the-pipe");
    let place = room.at("door");
    let _listener = listener_at(&place);
    let pipe = opened(&pipe_named_at(&place)).unwrap();
    assert_eq!(who_may_use_the_pipe(&pipe), the_user_and_the_system());
}

#[test]
fn a_client_of_another_computer_is_refused() {
    let room = Room::for_the_test("other-computer");
    let place = room.at("door");
    let _listener = listener_at(&place);
    let pipe = pipe_named_at(&place);
    let over_the_network = pipe.replacen(r"\\.\", &format!(r"\\{}\", name_of_this_computer()), 1);
    assert_ne!(pipe, over_the_network);
    opened(&over_the_network).unwrap_err();
    opened(&pipe).unwrap();
}

#[test]
fn a_pipe_has_another_name_at_each_start() {
    let room = Room::for_the_test("names-of-the-pipe");
    let place = room.at("door");
    let first = listener_at(&place);
    let before = pipe_named_at(&place);
    drop(first);
    let _second = listener_at(&place);
    assert_ne!(pipe_named_at(&place), before);
    Endpoint::connect(&place).unwrap();
}

#[test]
fn a_pipe_that_another_process_opened_under_the_name_is_not_used() {
    let room = Room::for_the_test("another-process");
    let place = room.at("door");
    let _listener = listener_at(&place);
    let pipe = pipe_named_at(&place);
    fs::write(&place, format!("{pipe}\n4\n")).unwrap();
    let failure = Endpoint::connect(&place).unwrap_err();
    assert_eq!(
        failure.of_the_system().map(io::Error::kind),
        Some(ErrorKind::ConnectionRefused)
    );
}

#[test]
fn the_pipe_of_a_listener_goes_with_it() {
    let room = Room::for_the_test("listener-that-left");
    let place = room.at("door");
    let listener = listener_at(&place);
    let pipe = pipe_named_at(&place);
    drop(listener);
    wait_until(|| opened(&pipe).is_err_and(|cause| cause.kind() == ErrorKind::NotFound));
}
