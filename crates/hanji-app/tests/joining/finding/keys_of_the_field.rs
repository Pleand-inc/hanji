#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::told::{Clipboard, Modifier, Told};
use hanji_protocol::tabs::TabChange;

use super::searched::{
    ROWS_OF_THE_HISTORY, THREE_ERRORS, bar, count, enter, enter_with_shift, find, with_the_output,
    word,
};
use crate::holder_of_a_test::HolderOfATest;
use crate::names::field;
use crate::pressed_keys::{
    BACKSPACE, ESCAPE, LEFT, command, command_and_shift, control, named, with,
};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, cell, row_of, tabs};

const MOST_CHARACTERS: usize = 200;

fn with_an_open_bar(sought: &str) -> World {
    let mut world = World::of(tabs(1));
    find(&mut world, sought);
    world.forget_the_messages();
    world
}

fn paste(world: &mut World, text: &str) {
    world.press_and_let_go(command("v"));
    world.give_the_clipboard(Clipboard::Text(text.to_owned()));
}

fn asks_for_a_tab(world: &World) -> bool {
    matches!(changes(world)[..], [TabChange::Open(_)])
}

#[test]
fn a_paste_gives_the_field_its_first_line_and_no_program_a_byte() {
    for (text, first_line) in [("ls -la\n", "ls -la"), ("foo\nbar", "foo")] {
        let mut world = with_an_open_bar("");

        paste(&mut world, text);

        assert_eq!(word(&world), first_line);
        assert_eq!(world.typed(10), "");
    }
}

#[test]
fn a_paste_that_comes_after_the_bar_closed_goes_nowhere() {
    let mut world = with_an_open_bar("error");
    world.press_and_let_go(command("v"));
    world.click(1, (cell(1, 10), &[]));

    world.give_the_clipboard(Clipboard::Text("ls".to_owned()));

    assert_eq!(bar(&world), None);
    assert_eq!(world.typed(10), "");
}

#[test]
fn the_keys_that_move_delete_and_cut_change_the_field_alone() {
    let mut world = with_an_open_bar("error");

    world.press_and_let_go(named(LEFT));
    world.press_and_let_go(named(BACKSPACE));
    assert_eq!(word(&world), "errr");
    world.press_and_let_go(command("a"));
    world.press_and_let_go(command("x"));

    assert_eq!(word(&world), "");
    assert_eq!(world.copied(), ["errr"]);
    assert_eq!(world.typed(10), "");
}

#[test]
fn the_text_of_the_field_is_copied_and_stays() {
    let mut world = with_an_open_bar("error");

    world.press_and_let_go(command("a"));
    world.press_and_let_go(command("c"));

    assert_eq!(world.copied(), ["error"]);
    assert_eq!(word(&world), "error");
    assert_eq!(world.typed(10), "");
}

#[test]
fn a_word_that_is_deleted_and_taken_back_is_found_again() {
    let mut world = with_the_output(&THREE_ERRORS, ROWS_OF_THE_HISTORY);
    find(&mut world, "error 900");
    let found = count(&world);
    assert_eq!(found, "1/1");
    world.forget_the_messages();

    world.press_and_let_go(with(named(BACKSPACE), &[Modifier::Option]));
    assert_eq!(word(&world), "error ");
    world.press_and_let_go(command("z"));

    assert_eq!(word(&world), "error 900");
    assert_eq!(count(&world), found);
    world.press_and_let_go(command_and_shift("z"));
    assert_eq!(word(&world), "error ");
    assert_eq!(world.typed(10), "");
}

#[test]
fn the_keys_of_the_bar_come_before_a_binding_of_the_configuration() {
    let bound = r#"(bind-key "cmd+f" 'new-tab)"#;
    let mut world = World::with(HolderOfATest::with(tabs(1)), bound);
    world.show_rows(10, vec![row_of("error"), row_of("error")]);
    world.tell(Told::Chosen(MenuItem::Find.number()));
    world.type_text("error");
    world.forget_the_messages();

    world.press_and_let_go(enter());
    assert_eq!(count(&world), "2/2");
    world.press_and_let_go(enter_with_shift());
    assert_eq!(count(&world), "1/2");
    world.press_and_let_go(command("f"));
    assert_eq!(word(&world), "");
    world.press_and_let_go(named(ESCAPE));

    assert_eq!(bar(&world), None);
    assert_eq!(changes(&world), NO_CHANGE);
    assert_eq!(world.typed(10), "");
}

#[test]
fn a_key_that_the_field_does_not_use_goes_to_its_binding_or_its_item() {
    let bound = r#"(bind-key "ctrl+g" 'new-tab)"#;
    for key in [command("t"), control("g")] {
        let mut world = World::with(HolderOfATest::with(tabs(1)), bound);
        find(&mut world, "error");
        world.forget_the_messages();

        world.press_and_let_go(key);

        assert!(asks_for_a_tab(&world), "{:?}", changes(&world));
        assert_eq!(world.typed(10), "");
    }

    let mut world = with_an_open_bar("error");
    let before = world.session.app.fonts.size();
    world.press_and_let_go(command("="));
    assert!(world.session.app.fonts.size() > before);
}

#[test]
fn a_binding_goes_before_the_item_of_the_menu_that_has_its_key() {
    let bound = r#"(bind-key "cmd+=" 'new-tab)"#;
    let mut world = World::with(HolderOfATest::with(tabs(1)), bound);
    find(&mut world, "error");
    world.forget_the_messages();
    let before = world.session.app.fonts.size();

    world.press_and_let_go(command("="));

    assert!(asks_for_a_tab(&world), "{:?}", changes(&world));
    assert!(world.session.app.fonts.size().total_cmp(&before).is_eq());
}

#[test]
fn a_letter_goes_into_the_field_and_a_key_that_nothing_takes_nowhere() {
    let mut world = with_an_open_bar("");

    world.type_text("a");
    for letter in ["c", "k"] {
        world.press_and_let_go(control(letter));
    }

    assert_eq!(field(&world).unwrap().before, "a");
    assert_eq!(field(&world).unwrap().selected, "");
    assert_eq!(world.copied(), [""; 0]);
    assert_eq!(world.typed(10), "");
}

#[test]
fn the_field_takes_no_character_beyond_200() {
    let full = "b".repeat(MOST_CHARACTERS);
    let mut world = with_an_open_bar(&full);
    world.type_text("a");
    assert_eq!(word(&world), full);

    let mut world = with_an_open_bar("");
    paste(&mut world, &"b".repeat(300));
    assert_eq!(word(&world), full);
}
