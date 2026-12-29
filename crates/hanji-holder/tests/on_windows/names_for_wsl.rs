#![cfg(test)]

use crate::world::World;

const LIST: &str = "WSLENV";
const SAYS_ITS_LIST: &str = "echo [%WSLENV%]";

fn a_tab_and_its_drawer_have_the_lists(
    mut world: World,
    (of_the_tab, of_the_drawer): (&str, &str),
) {
    world.start();
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["cmd.exe", "/k", SAYS_ITS_LIST]);
    viewer.until_it_shows_in_one_line(terminal, &format!("[{of_the_tab}]"));
    let drawer = viewer.opens_the_drawer_of(terminal);
    viewer.types(drawer, &format!("{SAYS_ITS_LIST}\r"));
    viewer.until_it_shows_in_one_line(drawer, &format!("[{of_the_drawer}]"));
}

#[test]
fn a_holder_without_the_list_gives_a_tab_the_five_names_and_its_drawer_three() {
    let mut world = World::planned("no-list");
    world.lacks(LIST);
    a_tab_and_its_drawer_have_the_lists(
        world,
        (
            "COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION:HANJI_AGENT_SECRET:HANJI_HOLDER/p",
            "COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION",
        ),
    );
}

#[test]
fn the_names_of_hanji_follow_the_names_of_the_person() {
    let mut world = World::planned("names-of-the-person");
    world.has(LIST, "KEPT/p");
    a_tab_and_its_drawer_have_the_lists(
        world,
        (
            "KEPT/p:COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION:HANJI_AGENT_SECRET:HANJI_HOLDER/p",
            "KEPT/p:COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION",
        ),
    );
}

#[test]
fn a_name_that_the_list_holds_stays_as_it_is_and_is_not_named_again() {
    let mut world = World::planned("a-name-that-is-there");
    world.has(LIST, "COLORTERM/u:TERM_PROGRAM_VERSION");
    a_tab_and_its_drawer_have_the_lists(
        world,
        (
            "COLORTERM/u:TERM_PROGRAM_VERSION:TERM_PROGRAM:HANJI_AGENT_SECRET:HANJI_HOLDER/p",
            "COLORTERM/u:TERM_PROGRAM_VERSION:TERM_PROGRAM",
        ),
    );
}

#[test]
fn each_of_the_three_names_stays_with_the_flag_that_the_list_gives_it() {
    let mut world = World::planned("each-with-a-flag");
    world.has(LIST, "TERM_PROGRAM/w:COLORTERM/u:TERM_PROGRAM_VERSION/l");
    a_tab_and_its_drawer_have_the_lists(
        world,
        (
            "TERM_PROGRAM/w:COLORTERM/u:TERM_PROGRAM_VERSION/l:HANJI_AGENT_SECRET:HANJI_HOLDER/p",
            "TERM_PROGRAM/w:COLORTERM/u:TERM_PROGRAM_VERSION/l",
        ),
    );
}

#[test]
fn an_entry_of_the_person_for_a_name_of_an_agent_terminal_reaches_no_terminal() {
    let mut world = World::planned("names-of-an-agent");
    world.has(LIST, "HANJI_HOLDER/w:KEPT:HANJI_AGENT_SECRET/u");
    a_tab_and_its_drawer_have_the_lists(
        world,
        (
            "KEPT:COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION:HANJI_AGENT_SECRET:HANJI_HOLDER/p",
            "KEPT:COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION",
        ),
    );
}
