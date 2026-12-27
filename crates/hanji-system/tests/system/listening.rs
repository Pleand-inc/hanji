use std::fs;
use std::path::{Path, PathBuf};

use hanji_system::{Caller, Endpoint, Failure, Listener, Received, User};

use crate::room::{Room, mode_of};
use crate::waiting::becomes_readable;

const MOST_BYTES_OF_A_PLACE: usize = 103;

fn place_with(count_of_bytes: usize) -> PathBuf {
    Path::new("/").join("s".repeat(count_of_bytes - 1))
}

#[test]
fn a_caller_is_let_in_at_a_place_that_an_older_listener_left() {
    let room = Room::for_the_test("listener");
    let place = room.at("door");
    fs::write(&place, "").unwrap();
    let listener = Listener::open(place.clone(), User::of_this_program()).unwrap();
    assert_eq!(mode_of(&place), 0o600);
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
fn a_caller_of_another_user_is_turned_away() {
    let room = Room::for_the_test("another-user");
    let place = room.at("door");
    let this_user: u32 = User::of_this_program().to_string().parse().unwrap();
    let listener = Listener::open(place.clone(), User::numbered(this_user + 1)).unwrap();
    let mut calls = Endpoint::connect(&place).unwrap();
    assert!(becomes_readable(&listener));
    assert!(matches!(
        listener.next_caller().unwrap(),
        Caller::TurnedAway
    ));
    assert!(becomes_readable(&calls));
    assert_eq!(calls.receive(&mut [0]).unwrap(), Received::TheEnd);
}

#[test]
fn a_place_is_refused_when_its_path_is_too_long() {
    Listener::takes_the_place(&place_with(MOST_BYTES_OF_A_PLACE)).unwrap();
    let failure = Listener::takes_the_place(&place_with(MOST_BYTES_OF_A_PLACE + 1)).unwrap_err();
    assert!(matches!(failure, Failure::PathTooLong(104)));
}
