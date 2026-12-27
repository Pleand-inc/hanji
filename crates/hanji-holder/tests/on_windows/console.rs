use std::env;
use std::fs;

use hanji_protocol::terminal::End;

use crate::programs::{FILE, LINES, READS_ITS_LINES, arguments_of};
use crate::viewer::room;
use crate::world::World;

fn lines_that_end_with(end: &str) -> String {
    (0..LINES)
        .flat_map(|line| ["line ".to_owned(), line.to_string(), end.to_owned()])
        .collect()
}

fn holds_the_words(text: &str, words: [&str; 2]) -> bool {
    words
        .iter()
        .all(|word| text.split_whitespace().any(|other| other == *word))
}

#[test]
fn what_a_program_writes_is_on_the_screen_of_its_terminal() {
    let world = World::named("output");
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["cmd.exe", "/c", "echo hanji-on-windows"]);
    viewer.until_it_has_the_line(terminal, "hanji-on-windows");
}

#[test]
fn a_program_gets_the_size_of_its_terminal_and_each_new_size() {
    let world = World::named("sizes");
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["cmd.exe"]);
    viewer.types(terminal, "mode con & echo first-%OS%\r");
    viewer.until_it_has_the_line(terminal, "first-Windows_NT");
    let printed = viewer.text(terminal);
    assert!(holds_the_words(&printed, ["80", "24"]), "{printed}");
    viewer.has_room(terminal, room(100, 30));
    viewer.types(terminal, "mode con & echo second-%OS%\r");
    viewer.until_it_has_the_line(terminal, "second-Windows_NT");
    let printed = viewer.text(terminal);
    assert!(holds_the_words(&printed, ["100", "30"]), "{printed}");
}

#[test]
fn what_a_viewer_types_reaches_the_program() {
    let world = World::named("input");
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["cmd.exe"]);
    viewer.types(terminal, "echo typed-on-windows\r");
    viewer.until_it_has_the_line(terminal, "typed-on-windows");
}

#[test]
fn a_long_input_arrives_whole_and_in_order() {
    let mut world = World::planned("long-input");
    let file = world.room.at("lines");
    world.has(FILE, file.clone());
    world.start();
    let mut viewer = world.viewer();
    let own = env::current_exe().unwrap();
    let arguments = arguments_of("copies_its_lines");
    let words = [own.to_str().unwrap()]
        .into_iter()
        .chain(arguments.iter().map(String::as_str))
        .collect::<Vec<_>>();
    let terminal = viewer.opens(&words);
    viewer.until_it_shows(terminal, READS_ITS_LINES);
    viewer.types(terminal, &lines_that_end_with("\r"));
    assert_eq!(viewer.until_it_ended(terminal), End::Status(0));
    let written = fs::read_to_string(&file).unwrap();
    assert!(written == lines_that_end_with("\n"), "{}", written.len());
}

#[test]
fn control_and_c_ends_a_ping_and_the_prompt_is_shown_again() {
    let world = World::named("control-and-c");
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["cmd.exe"]);
    viewer.types(terminal, "ping -4 -t localhost\r");
    viewer.until_it_shows(terminal, "127.0.0.1");
    viewer.types(terminal, "\x03");
    viewer.until_it_has_the_line(terminal, r"C:\Windows>");
}
