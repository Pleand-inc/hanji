#![cfg(test)]

use std::time::Duration;

use hanji_protocol::answer::Outcome;
use hanji_protocol::terminal::End;

use crate::programs::{Copy, command_interpreter};
use crate::world::{PATIENCE, World, wait_until};

const LONGEST_END_OF_WHAT_IS_LEFT: Duration = Duration::from_secs(5);

fn wait_for_the_start_of(program: &Copy) {
    wait_until("a program that starts", PATIENCE, || program.was_started());
    assert!(program.runs());
}

fn is_gone_in_time(program: &Copy) {
    wait_until("the end of a program", LONGEST_END_OF_WHAT_IS_LEFT, || {
        !program.runs()
    });
}

#[test]
fn the_end_is_told_with_its_status_after_the_last_output() {
    let world = World::named("last-line");
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["cmd.exe", "/c", "pause & echo last-line & exit 7"]);
    viewer.until_it_shows(terminal, ". . .");
    viewer.types(terminal, " ");
    assert_eq!(viewer.until_it_ended(terminal), End::Status(7));
    assert!(viewer.has_the_line(terminal, "last-line"));
}

#[test]
fn a_program_that_is_left_in_the_console_ends_with_the_first_one() {
    let world = World::named("left-in-the-console");
    let left = Copy::of_this_program(&world.room, "left");
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["cmd.exe"]);
    viewer.types(terminal, &left.line_that_starts_it("/b"));
    wait_for_the_start_of(&left);
    viewer.types(terminal, "exit\r");
    viewer.until_it_ended(terminal);
    is_gone_in_time(&left);
}

#[test]
fn an_ended_tab_is_started_again() {
    let world = World::named("started-again");
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["cmd.exe"]);
    viewer.types(terminal, "exit\r");
    assert_eq!(viewer.until_it_ended(terminal), End::Status(0));
    assert_eq!(viewer.starts_again(terminal), Outcome::Accepted);
    viewer.types(terminal, "echo again-%OS%\r");
    viewer.until_it_has_the_line(terminal, "again-Windows_NT");
}

#[test]
fn the_programs_end_with_a_holder_that_is_ended_from_outside() {
    let mut world = World::named("ended-from-outside");
    let shell = Copy::of(&command_interpreter(), &world.room, "shell");
    let inside = Copy::of_this_program(&world.room, "inside");
    let apart = Copy::of_this_program(&world.room, "apart");
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&[shell.path()]);
    viewer.types(terminal, &inside.line_that_starts_it("/b"));
    viewer.types(terminal, &apart.line_that_starts_it("/min"));
    wait_for_the_start_of(&inside);
    wait_for_the_start_of(&apart);
    assert!(shell.runs());
    world.kill();
    for program in [&shell, &inside, &apart] {
        is_gone_in_time(program);
    }
}

#[test]
fn a_holder_that_is_told_to_end_ends_its_programs_and_itself() {
    let mut world = World::named("told-to-end");
    let shell = Copy::of(&command_interpreter(), &world.room, "shell");
    let mut viewer = world.viewer();
    viewer.opens(&[shell.path()]);
    assert!(shell.runs());
    assert_eq!(world.end().code(), Some(0));
    assert!(!shell.runs());
}
