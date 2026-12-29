#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::told::Told;

use super::shown::{are_open, opened_with, press_the_key_of_the_settings, started_with};
use crate::as_shipped::{click_the_button, middle_of_the_row};
use crate::pressed_keys::{ESCAPE, command, named};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, tab, tabs, with_a_drawer};

const WAYS: [fn(&mut World); 4] = [
    |world| world.press_and_let_go(named(ESCAPE)),
    press_the_key_of_the_settings,
    |world| click_the_button(world, "닫기"),
    |world| world.tell(Told::Chosen(MenuItem::OpenTheSettings.number())),
];

fn opened_while_the_drawer_had_the_keyboard() -> World {
    let mut world = started_with(vec![with_a_drawer(tab(1)), tab(2)], &[]);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    world.forget();
    press_the_key_of_the_settings(&mut world);
    world
}

fn has_the_drawer_with_the_keyboard(world: &mut World) {
    assert!(!are_open(world));
    assert_eq!(world.session.app.scene.terminals.len(), 2);
    assert_eq!(world.holder.typed_into(10), b"");
    assert_eq!(world.holder.typed_into(11), b"");
    world.type_text("a");
    assert_eq!(world.typed(11), "a");
}

#[test]
fn each_way_out_gives_the_next_key_to_the_terminal_that_had_the_keyboard() {
    for close in WAYS {
        let mut world = opened_while_the_drawer_had_the_keyboard();
        close(&mut world);
        has_the_drawer_with_the_keyboard(&mut world);
    }
}

#[test]
fn a_row_of_the_list_shows_its_tab_in_the_place_of_the_settings() {
    for (row, shown, terminal) in [("탭 1", 1, 10), ("탭 2", 2, 20)] {
        let mut world = opened_with(tabs(2), &[]);
        let middle = middle_of_the_row(&world, row);
        world.click(1, (middle, &[]));
        assert!(!are_open(&world));
        assert_eq!(world.shown_tab(), Some(shown));
        world.type_text("y");
        assert_eq!(world.typed(terminal), "y");
    }
}

#[test]
fn the_key_to_close_closes_the_settings_and_leaves_the_drawer_the_keyboard() {
    let mut world = opened_while_the_drawer_had_the_keyboard();
    world.press_and_let_go(command("w"));
    assert_eq!(changes(&world), NO_CHANGE);
    has_the_drawer_with_the_keyboard(&mut world);
}

#[test]
fn the_key_to_close_leaves_a_window_without_a_tab_open() {
    let mut world = opened_with(Vec::new(), &[]);
    world.press_and_let_go(command("w"));
    assert!(!are_open(&world));
    assert!(!world.has_told(&Order::Act(Act::CloseTheWindow)));
}
