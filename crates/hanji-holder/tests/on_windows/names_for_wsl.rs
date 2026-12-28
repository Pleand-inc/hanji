#![cfg(test)]

use crate::world::World;

const LIST: &str = "WSLENV";

fn a_tab_has_the_list(mut world: World, list: &str) {
    world.start();
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["cmd.exe", "/c", "echo %WSLENV%"]);
    viewer.until_it_has_the_line(terminal, list);
}

#[test]
fn a_holder_without_the_list_gives_the_three_names() {
    let mut world = World::planned("no-list");
    world.lacks(LIST);
    a_tab_has_the_list(world, "COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION");
}

#[test]
fn the_three_names_follow_the_names_of_the_person() {
    let mut world = World::planned("names-of-the-person");
    world.has(LIST, "KEPT/p");
    a_tab_has_the_list(world, "KEPT/p:COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION");
}

#[test]
fn a_name_that_the_list_holds_stays_as_it_is_and_is_not_named_again() {
    let mut world = World::planned("a-name-that-is-there");
    world.has(LIST, "COLORTERM/u:TERM_PROGRAM_VERSION");
    a_tab_has_the_list(world, "COLORTERM/u:TERM_PROGRAM_VERSION:TERM_PROGRAM");
}
