#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::told::{Clipboard, Told};
use hanji_protocol::tabs::TabChange;

use super::added::{
    GOES_TO_WHAT_IS_BLOCKED, GOES_TO_WHAT_IS_DONE, is_blocked, is_done,
    open_the_drawer_that_was_asked_for, send_the_line, that_adds,
};
use crate::pressed_keys::command;
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, cell, row_of_the_list, tab, tabs, with_a_drawer};

const AT_ONCE: u64 = 300;

fn that_went_to_the_second_of(count: u64) -> World {
    let mut world = that_adds(GOES_TO_WHAT_IS_DONE, tabs(count));
    is_done(&mut world, 2);
    assert_eq!(world.shown_tab(), Some(2));
    world
}

fn typed_into(world: &World, terminals: [u64; 2]) -> [String; 2] {
    terminals.map(|terminal| String::from_utf8(world.holder.typed_into(terminal)).unwrap())
}

#[test]
fn a_return_as_the_tab_changes_goes_to_the_tab_from_before() {
    let mut world = that_adds(GOES_TO_WHAT_IS_BLOCKED, tabs(2));
    is_blocked(&mut world, 2);
    assert_eq!(world.shown_tab(), Some(2));
    world.wait(AT_ONCE);
    send_the_line(&mut world);
    assert_eq!(world.shown_tab(), Some(1));
    assert_eq!(typed_into(&world, [10, 20]), ["\r", ""]);
}

#[test]
fn a_person_who_types_on_stays_in_the_tab_from_before() {
    let mut world = that_went_to_the_second_of(2);
    for _ in 0..5 {
        world.wait(AT_ONCE);
        world.type_text("a");
        assert_eq!(world.shown_tab(), Some(1));
    }
    assert_eq!(typed_into(&world, [10, 20]), ["aaaaa", ""]);
}

#[test]
fn a_key_brings_the_tab_back_for_less_than_a_second() {
    for (after, typed) in [(999, ["l", ""]), (1_000, ["", "l"])] {
        let mut world = that_went_to_the_second_of(2);
        world.wait(after);
        world.type_text("l");
        assert_eq!(typed_into(&world, [10, 20]), typed);
    }
}

#[test]
fn the_key_of_a_command_acts_at_the_tab_from_before() {
    let mut closes = that_went_to_the_second_of(3);
    closes.wait(AT_ONCE);
    closes.press_and_let_go(command("w"));
    assert!(matches!(
        changes(&closes)[..],
        [TabChange::Close { tab, .. }] if tab.0 == 1
    ));

    let mut goes_on = that_went_to_the_second_of(3);
    goes_on.wait(AT_ONCE);
    goes_on.press_and_let_go(command("3"));
    goes_on.type_text("l");
    assert_eq!(goes_on.shown_tab(), Some(3));
    assert_eq!(goes_on.typed(30), "l");
}

#[test]
fn a_key_after_two_functions_in_a_row_brings_back_what_was_there_before_the_first() {
    for (between, after) in [(400, 300), (900, 600)] {
        let mut world = that_went_to_the_second_of(3);
        world.wait(between);
        is_done(&mut world, 3);
        assert_eq!(world.shown_tab(), Some(3));
        world.wait(after);
        world.type_text("l");
        assert_eq!(world.shown_tab(), Some(1));
        assert_eq!(world.typed(10), "l");
    }
}

#[test]
fn a_key_does_nothing_when_the_tab_from_before_is_closed() {
    let closes = "(add-hook :tab-done (lambda (id) (begin (select-tab id) (close-tab 1))))";
    let acts: [fn(&mut World); 2] = [send_the_line, |world| world.press_and_let_go(command("w"))];
    for act in acts {
        let mut world = that_adds(closes, tabs(3));
        is_done(&mut world, 2);
        world.holder.take_the_tabs(vec![tab(2), tab(3)]);
        world.holder.accept_the_last();
        world.settle();
        world.forget();
        world.wait(AT_ONCE);
        act(&mut world);
        assert_eq!(world.shown_tab(), Some(2));
        assert_eq!(typed_into(&world, [20, 30]), ["", ""]);
        assert_eq!(changes(&world), NO_CHANGE);
    }
}

#[test]
fn a_return_as_a_function_closes_the_shown_tab_reaches_no_other_tab() {
    let mut world = that_adds("(add-hook :tab-done (lambda (id) (close-tab id)))", tabs(2));
    is_done(&mut world, 1);
    world.holder.take_the_tabs(vec![tab(2)]);
    world.holder.accept_the_last();
    world.settle();
    assert_eq!(world.shown_tab(), Some(2));
    world.wait(AT_ONCE);
    send_the_line(&mut world);
    assert_eq!(world.typed(20), "");

    world.wait(1_000);
    world.type_text("l");
    assert_eq!(world.typed(20), "l");
}

fn paste_from_the_menu_bar(world: &mut World) {
    world.tell(Told::Chosen(MenuItem::Paste.number()));
    world.give_the_clipboard(Clipboard::Text("ls".to_owned()));
}

#[test]
fn a_text_and_an_item_of_the_menu_bar_go_to_the_drawer_that_had_the_keyboard() {
    let gives: [fn(&mut World); 2] = [
        |world| world.tell(Told::Text("ls".to_owned())),
        paste_from_the_menu_bar,
    ];
    for give in gives {
        let mut world = that_adds(GOES_TO_WHAT_IS_DONE, vec![with_a_drawer(tab(1)), tab(2)]);
        let in_the_drawer = world.in_the_drawer(1, 1);
        world.click(1, (in_the_drawer, &[]));
        world.wait(2_000);
        is_done(&mut world, 2);
        assert_eq!(world.shown_tab(), Some(2));
        world.wait(AT_ONCE);
        give(&mut world);
        assert_eq!(world.shown_tab(), Some(1));
        world.type_text("l");
        assert_eq!(typed_into(&world, [11, 20]), ["lsl", ""]);
    }
}

#[test]
fn a_key_as_the_drawer_opens_goes_to_the_agent_and_the_drawer_stays() {
    let opens = "(add-hook :tab-done (lambda (id) (open-drawer id)))";
    let mut world = that_adds(opens, tabs(1));
    is_done(&mut world, 1);
    open_the_drawer_that_was_asked_for(&mut world, tabs(1));
    world.wait(AT_ONCE);
    world.type_text("l");
    assert_eq!(typed_into(&world, [10, 11]), ["l", ""]);
    assert_eq!(world.session.app.scene.terminals.len(), 2);
}

#[test]
fn a_click_takes_the_place_of_what_was_there_before() {
    for (place, shown) in [(cell(1, 0), 2), (row_of_the_list(2), 3)] {
        let mut world = that_went_to_the_second_of(3);
        world.click(1, (place, &[]));
        world.type_text("l");
        assert_eq!(world.shown_tab(), Some(shown));
        assert_eq!(world.typed(shown * 10), "l");
    }
}
