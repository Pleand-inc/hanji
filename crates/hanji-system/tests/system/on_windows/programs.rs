use std::fs;

use hanji_system::Size;

use super::console::{Console, SIZE, invocation};
use super::other_programs::{FILE, LINES, invocation_of};
use crate::room::Room;

fn lines_that_end_with(end: &str) -> String {
    (0..LINES)
        .flat_map(|line| ["line ".to_owned(), line.to_string(), end.to_owned()])
        .collect()
}

fn holds_the_word(text: &str, word: &str) -> bool {
    text.split_whitespace().any(|other| other == word)
}

#[test]
fn what_is_typed_reaches_the_program() {
    let mut console = Console::start(&invocation("cmd.exe", &[]));
    console.write(b"echo typed-%OS%\r");
    console.until("typed-Windows_NT");
}

#[test]
fn a_program_gets_the_size_of_its_terminal_and_each_new_size() {
    let mut console = Console::start(&invocation("cmd.exe", &[]));
    console.write(b"mode con & echo first-%OS%\r");
    let printed = console.until("first-Windows_NT");
    assert!(holds_the_word(&printed, "97"), "{printed:?}");
    assert!(holds_the_word(&printed, "23"), "{printed:?}");
    console
        .terminal
        .resize(Size {
            columns: 113,
            rows: 37,
            ..SIZE
        })
        .unwrap();
    console.write(b"mode con & echo second-%OS%\r");
    let printed = console.until("second-Windows_NT");
    assert!(holds_the_word(&printed, "113"), "{printed:?}");
    assert!(holds_the_word(&printed, "37"), "{printed:?}");
}

#[test]
fn a_long_input_arrives_whole_and_in_order() {
    let room = Room::for_the_test("long-input");
    let file = room.at("lines");
    let mut start = invocation_of("copies_its_lines");
    start.environment.insert(FILE.into(), file.clone().into());
    let mut console = Console::start(&start);
    console.until("reads-its-lines");
    let typed = lines_that_end_with("\r");
    let mut rest = typed.as_bytes();
    while !rest.is_empty() {
        let count = console.terminal.write(rest).unwrap();
        rest = &rest[count..];
        console.terminal.read();
    }
    console.end();
    let written = fs::read_to_string(&file).unwrap();
    assert!(written == lines_that_end_with("\n"), "{}", written.len());
}

#[test]
fn a_program_starts_in_the_folder_that_was_asked() {
    let room = Room::for_the_test("folder-of-a-start");
    let mut start = invocation("cmd.exe", &["/c", "cd"]);
    start.folder = Some(room.path().to_owned());
    let mut console = Console::start(&start);
    console.end();
    let name = room.path().file_name().unwrap().to_string_lossy();
    assert!(console.text().contains(name.as_ref()));
}
