use std::os::windows::process::CommandExt;

use hanji_system::{End, WayToEnd};

use super::console::{Console, invocation, wait_until};
use super::other_programs::{Copy, FOLDER, invocation_of, program};
use crate::room::Room;

const CREATE_NEW_PROCESS_GROUP: u32 = 0x200;

#[test]
fn the_end_is_told_with_the_last_output_and_the_status() {
    let mut console = Console::start(&invocation("cmd.exe", &["/c", "echo last-line & exit 7"]));
    assert!(console.program.is_there());
    assert_eq!(console.end(), End::Status(7));
    assert!(console.text().contains("last-line"));
    assert!(!console.program.is_there());
}

#[test]
fn a_program_ends_by_the_way_that_is_asked() {
    for way in [WayToEnd::HangUp, WayToEnd::Kill] {
        let mut console = Console::start(&invocation("ping.exe", &["-t", "127.0.0.1"]));
        console.until("127.0.0.1");
        console.program.end_with(None, way);
        assert_ne!(console.end(), End::Status(0), "{way:?}");
    }
}

#[test]
fn a_program_that_is_left_in_the_console_ends_with_the_first_one() {
    let room = Room::for_the_test("left-in-the-console");
    let left = Copy::of_this_program(&room, "left");
    let mut console = Console::start(&invocation("cmd.exe", &[]));
    console.write(left.line_that_starts_it("/b").as_bytes());
    wait_until(|| left.was_started());
    assert!(left.runs());
    console.write(b"exit\r");
    console.end();
    wait_until(|| !left.runs());
}

#[test]
fn the_programs_end_with_the_program_that_started_them() {
    let room = Room::for_the_test("ended-holder");
    let inside = Copy::of_this_program(&room, "inside");
    let apart = Copy::of_this_program(&room, "apart");
    let mut holder = program("holds_a_console_with_two_programs")
        .env(FOLDER, room.path())
        .spawn()
        .unwrap();
    wait_until(|| inside.was_started() && apart.was_started());
    assert!(inside.runs() && apart.runs());
    holder.kill().unwrap();
    holder.wait().unwrap();
    wait_until(|| !inside.runs() && !apart.runs());
}

#[test]
fn a_program_is_told_to_end_by_control_and_c() {
    let mut console = Console::start(&invocation_of("tells_when_it_is_told_to_end"));
    console.until("waits-for-the-word");
    console.write(b"\x03");
    console.until("was-told-to-end");
    assert_eq!(console.end(), End::Status(0));
}

#[test]
fn control_and_c_ends_a_ping_of_a_holder_that_was_started_to_ignore_it() {
    let holder = program("ends_a_ping_by_control_and_c")
        .creation_flags(CREATE_NEW_PROCESS_GROUP)
        .status()
        .unwrap();
    assert!(holder.success());
}
