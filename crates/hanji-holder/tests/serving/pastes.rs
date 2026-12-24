#![cfg(test)]

use std::thread;

use crate::input::program_that_reads_when_told;
use crate::world::{World, wait_until};

const BYTES_OF_THE_PASTE: usize = 1_000_000;
const LETTERS_OF_THE_OTHER_VIEWER: usize = 1_000;

#[test]
fn a_paste_with_its_marks_arrives_whole_while_another_viewer_types() {
    let world = World::named("paste-beside-typing");
    let mut viewer = world.viewer();
    let terminal = program_that_reads_when_told(&world, &mut viewer, "read");
    let mut other = world.viewer();
    world.holds("go");
    other.types(terminal, "b");
    let typing = thread::spawn(move || {
        for _ in 1..LETTERS_OF_THE_OTHER_VIEWER {
            other.types(terminal, "b");
        }
        other.ping();
        other.input_refusals.len()
    });
    let paste = format!("\u{1b}[200~{}\u{1b}[201~", "a".repeat(BYTES_OF_THE_PASTE));
    viewer.types(terminal, &paste);
    viewer.ping();
    assert_eq!(typing.join().unwrap(), 0);
    assert_eq!(viewer.input_refusals, []);
    let length = paste.len() + LETTERS_OF_THE_OTHER_VIEWER;
    wait_until("everything that was typed", || {
        world.file("read").len() >= length
    });
    let read = world.file("read");
    let (before, after) = read.split_once(&paste).unwrap();
    let of_the_other = [before, after].concat();
    assert_eq!(of_the_other, "b".repeat(LETTERS_OF_THE_OTHER_VIEWER));
}
