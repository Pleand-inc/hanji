#![cfg(test)]

use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use hanji_system::{Failure, Invocation, PseudoTerminal, Wakes};

use super::console::{Console, SIZE, invocation};
use crate::room::Room;

fn command_interpreter() -> PathBuf {
    PathBuf::from(env::var_os("SystemRoot").unwrap()).join(r"System32\cmd.exe")
}

fn with_the_path(mut start: Invocation, room: &Room) -> Invocation {
    let before = start
        .environment
        .extract_if(.., |name, _| name.eq_ignore_ascii_case("PATH"))
        .map(|(_, folders)| folders)
        .next()
        .unwrap();
    let folders = env::split_paths(&before).chain([room.path().to_owned()]);
    let folders: OsString = env::join_paths(folders).unwrap();
    start.environment.insert("Path".into(), folders);
    start
}

fn printed_by(start: &Invocation) -> String {
    let mut console = Console::start(start);
    console.end();
    console.text()
}

#[test]
fn a_program_is_found_by_its_name_in_a_folder_of_the_path() {
    let room = Room::for_the_test("path");
    fs::copy(command_interpreter(), room.at("only-here.exe")).unwrap();
    let start = invocation("only-here", &["/c", "echo found"]);
    assert!(printed_by(&with_the_path(start, &room)).contains("found"));
}

#[test]
fn a_file_of_the_command_interpreter_gets_its_arguments_as_they_are() {
    let room = Room::for_the_test("shim");
    fs::write(room.at("shim"), "#!/bin/sh\n").unwrap();
    fs::write(room.at("shim.cmd"), "@echo from-a-shim %1\r\n").unwrap();
    let start = invocation("shim", &["%OS% & 100% sure"]);
    let printed = printed_by(&with_the_path(start, &room));
    assert!(
        printed.contains("from-a-shim \"%OS% & 100% sure\""),
        "{printed:?}"
    );
}

fn with_the_room_as_its_path(mut start: Invocation, room: &Room) -> Invocation {
    start
        .environment
        .retain(|name, _| !name.eq_ignore_ascii_case("PATH"));
    start.environment.insert("Path".into(), room.path().into());
    start
}

#[test]
fn a_program_that_no_folder_holds_is_not_started_and_is_named_where_the_path_holds_no_wsl() {
    let (_, waker) = Wakes::pair().unwrap();
    let mut terminal = PseudoTerminal::open(SIZE).unwrap();
    let room = Room::for_the_test("no-such-program");
    let start = with_the_room_as_its_path(invocation("nowhere-at-all", &[]), &room);
    let failure = terminal.start(&start, &waker).unwrap_err();
    assert!(failure.to_string().contains("nowhere-at-all"));
    let Failure::Refused(cause) = failure else {
        panic!("{failure:?} was told");
    };
    assert_eq!(cause.kind(), ErrorKind::NotFound);
}
