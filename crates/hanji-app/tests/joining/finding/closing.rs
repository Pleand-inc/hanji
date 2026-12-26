#![cfg(test)]

use hanji_configuration::pipe::told::{Key, Modifier, Told};
use hanji_protocol::tabs::Tab;

use super::searched::{
    ROWS_OF_THE_HISTORY, bar, current, find, letters, marks, with_the_output, word,
};
use crate::as_shipped::middle_of_the_row;
use crate::elsewhere::world_with_others::{AT_WORK, WorldWithOthers};
use crate::holder_of_a_test::HolderOfATest;
use crate::lists::click_at;
use crate::names::field;
use crate::pressed_keys::{ESCAPE, command, letter, named, with};
use crate::world::{World, cell, tab, tabs, with_a_drawer};

const MIDDLE: u16 = 14;
const NAME: &str = "결제";

fn at_a_match_in_the_history() -> World {
    let mut world = with_the_output(&[(500, "error")], ROWS_OF_THE_HISTORY);
    find(&mut world, "error");
    assert_eq!(current(&world), Some(letters(MIDDLE, 0..5)));
    world
}

fn with_command_and_shift(text: &str) -> Key {
    with(letter(text), &[Modifier::Command, Modifier::Shift])
}

fn as_shipped_with(tab: Tab) -> World {
    World::as_shipped(HolderOfATest::with(vec![tab]))
}

fn with_the_drawer_closed(tab: Tab) -> Tab {
    Tab {
        drawer_is_open: false,
        ..tab
    }
}

#[test]
fn escape_closes_the_bar_and_leaves_the_rows_without_a_mark() {
    let mut world = at_a_match_in_the_history();
    let before = world.rows_shown(0);

    world.press_and_let_go(named(ESCAPE));

    assert_eq!(bar(&world), None);
    assert_eq!(marks(&world), []);
    assert_eq!(current(&world), None);
    assert_eq!(world.rows_shown(0), before);
    assert_eq!(world.typed(10), "");
    world.type_text("y");
    assert_eq!(world.typed(10), "y");
}

#[test]
fn a_double_click_on_the_match_closes_the_bar_and_selects_the_word() {
    let mut world = at_a_match_in_the_history();
    let before = world.rows_shown(0);

    world.click(2, (cell(1, MIDDLE), &[]));

    assert_eq!(bar(&world), None);
    assert_eq!(world.rows_shown(0), before);
    let selected = world.session.app.scene.terminals[0].selection;
    assert_eq!(selected, Some(letters(MIDDLE, 0..5)));
}

#[test]
fn another_tab_and_the_one_before_are_shown_without_the_bar() {
    let mut world = World::of(tabs(2));
    find(&mut world, "error");

    world.press_and_let_go(command("2"));
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(bar(&world), None);

    world.press_and_let_go(command("1"));
    assert_eq!(world.shown_tab(), Some(1));
    assert_eq!(bar(&world), None);
}

#[test]
fn the_settings_open_over_the_bar_and_close_it() {
    let mut world = World::of(tabs(1));
    find(&mut world, "error");

    world.press_and_let_go(command(","));

    assert_eq!(bar(&world), None);
    assert!(world.labels().contains(&"설정"));
    world.press_and_let_go(named(ESCAPE));
    assert_eq!(bar(&world), None);
}

#[test]
fn another_computer_is_shown_without_the_bar_and_gets_the_keys() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    find(&mut others.world, "error");
    assert_eq!(word(&others.world), "error");

    others.attach_to(AT_WORK);

    assert_eq!(bar(&others.world), None);
    others.world.type_text("y");
    others.wait_until("the key at the other computer", |others| {
        others.computer(AT_WORK).holder.typed_into(10) == b"y"
    });
}

#[test]
fn the_searched_drawer_closes_with_its_bar_and_the_agent_gets_the_keys() {
    let mut world = as_shipped_with(with_a_drawer(tab(1)));
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    find(&mut world, "error");
    world.forget_the_messages();

    world.press_and_let_go(command("j"));
    world.tell_the_tabs(vec![with_the_drawer_closed(with_a_drawer(tab(1)))]);
    world.holder.accept_the_last();
    world.settle();

    assert_eq!(field(&world), None);
    assert_eq!(world.session.app.scene.terminals.len(), 1);
    world.type_text("y");
    assert_eq!(world.typed(10), "y");
}

#[test]
fn a_key_that_opens_the_drawer_or_moves_the_keyboard_to_it_closes_the_bar() {
    let open = with_a_drawer(tab(1));
    let closed = with_the_drawer_closed(open.clone());
    let cases = [
        (closed, command("j"), true),
        (open.clone(), with_command_and_shift("j"), false),
    ];
    for (shown, key, asks_the_holder) in cases {
        let mut world = as_shipped_with(shown);
        find(&mut world, "error");
        world.forget_the_messages();

        world.press_and_let_go(key);
        if asks_the_holder {
            world.tell_the_tabs(vec![open.clone()]);
            world.holder.accept_the_last();
            world.settle();
        }

        assert_eq!(field(&world), None);
        assert_eq!(world.session.app.scene.terminals.len(), 2);
        world.type_text("y");
        assert_eq!(world.typed(11), "y");
    }
}

#[test]
fn a_renaming_closes_the_bar_and_takes_the_keys() {
    let ways: [fn(&mut World); 2] = [
        |world| world.press_and_let_go(with_command_and_shift("r")),
        |world| {
            let row = middle_of_the_row(world, NAME);
            click_at(world, (row, 1_000));
            click_at(world, (row, 1_200));
        },
    ];
    for rename in ways {
        let mut world = as_shipped_with(Tab {
            name: NAME.to_owned(),
            ..tab(1)
        });
        find(&mut world, "error");

        rename(&mut world);
        world.tell(Told::Text("정산".to_owned()));

        let in_the_row = field(&world).unwrap().area;
        assert!(in_the_row.x < world.area_of_the_terminal(0).x);
        assert_eq!(word(&world), "정산");
        world.press_and_let_go(named(ESCAPE));
        assert_eq!(field(&world), None);
    }
}
