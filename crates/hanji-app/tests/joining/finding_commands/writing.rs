#![cfg(test)]

use super::palette::{
    COUNT_OF_THE_DEFAULT_COMMANDS, every_command, is_open, opened_over, opened_with_the_init,
    paste, rows, text_of_the_field, write,
};
use crate::names::field;
use crate::pressed_keys::{BACKSPACE, LEFT, command, command_and_shift, named};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, tabs};

const MOST_CHARACTERS: usize = 1_000;

fn that_holds(text: &str) -> World {
    let mut world = opened_over(tabs(1));
    write(&mut world, text);
    world
}

#[test]
fn a_paste_over_the_selected_text_leaves_its_first_line() {
    let mut world = that_holds("zz");

    world.press_and_let_go(command("a"));
    paste(&mut world, "서랍\n탭");

    assert_eq!(text_of_the_field(&world), "서랍");
    assert_eq!(rows(&world), rows(&that_holds("서랍")));
}

#[test]
fn the_cursor_moves_and_the_letter_before_it_is_deleted() {
    let mut world = that_holds("탭a");

    world.press_and_let_go(named(LEFT));
    world.press_and_let_go(named(BACKSPACE));
    world.press_and_let_go(command("a"));
    world.press_and_let_go(command("c"));

    assert_eq!(text_of_the_field(&world), "a");
    assert_eq!(world.copied(), ["a"]);
}

#[test]
fn a_key_of_the_field_goes_before_its_binding() {
    let mut world = opened_with_the_init(tabs(1), "(bind-key \"cmd+a\" 'new-tab)");
    write(&mut world, "탭");

    world.press_and_let_go(command("a"));

    assert!(is_open(&world));
    assert_eq!(field(&world).unwrap().selected, "탭");
    assert_eq!(changes(&world), NO_CHANGE);
}

#[test]
fn a_text_that_is_cut_leaves_an_empty_field_and_every_command() {
    let mut world = that_holds("탭");

    world.press_and_let_go(command("a"));
    world.press_and_let_go(command("x"));

    assert_eq!(world.copied(), ["탭"]);
    assert_eq!(text_of_the_field(&world), "");
    let commands = every_command(&mut world);
    assert_eq!(commands.len(), COUNT_OF_THE_DEFAULT_COMMANDS);
}

#[test]
fn a_cut_that_is_taken_back_gives_the_list_of_the_text_again() {
    let mut world = that_holds("탭");
    let listed = rows(&world).join("\n");

    world.press_and_let_go(command("a"));
    world.press_and_let_go(command("x"));
    let of_an_empty_field = rows(&world).join("\n");
    assert_ne!(of_an_empty_field, listed);
    world.press_and_let_go(command("z"));

    assert_eq!(text_of_the_field(&world), "탭");
    assert_eq!(rows(&world).join("\n"), listed);
    world.press_and_let_go(command_and_shift("z"));
    assert_eq!(text_of_the_field(&world), "");
    assert_eq!(rows(&world).join("\n"), of_an_empty_field);
}

#[test]
fn a_longer_text_is_cut_at_1_000_characters() {
    let mut world = that_holds("");

    paste(&mut world, &"a".repeat(1_100));

    assert_eq!(text_of_the_field(&world), "a".repeat(MOST_CHARACTERS));
    world.type_text("b");
    assert_eq!(text_of_the_field(&world), "a".repeat(MOST_CHARACTERS));
}
