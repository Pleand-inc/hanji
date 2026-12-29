#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::Told;
use hanji_protocol::tabs::TabChange;

use super::shown::{are_open, opened_with, press_the_key_of_the_settings, started_with};
use crate::as_shipped::middle_of_the_row;
use crate::pressed_keys::{ENTER, ESCAPE, command, control, letter, letter_key, named};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{CELL, World, tabs};

const CODE_OF_G: u16 = 5;

fn goes_past_the_input_method(world: &World) -> Option<bool> {
    world.orders.iter().rev().find_map(|order| {
        if let Order::UseKeyRules(rules) = order {
            Some(rules.every_key_goes_to_the_app)
        } else {
            None
        }
    })
}

#[test]
fn a_key_over_the_settings_reaches_no_program_and_a_bound_one_runs_its_command() {
    let mut world = opened_with(tabs(1), &[]);
    let hangul = letter_key(CODE_OF_G, ("ㅎ", "g"));
    for key in [letter("a"), control("c"), named(ENTER), hangul] {
        world.press_and_let_go(key);
    }
    assert_eq!(world.holder.typed_into(10), b"");
    assert_eq!(goes_past_the_input_method(&world), Some(true));
    assert!(are_open(&world));

    world.press_and_let_go(command("t"));
    assert!(matches!(changes(&world)[..], [TabChange::Open(_)]));
    world.tell_the_tabs(tabs(2));
    world.holder.accept_the_last_with(2);
    world.settle();

    assert!(!are_open(&world));
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(goes_past_the_input_method(&world), Some(false));
}

#[test]
fn escape_ends_a_drag_and_leaves_the_settings_open() {
    let mut world = opened_with(tabs(3), &[]);
    let [first, last] = ["탭 1", "탭 3"].map(|row| middle_of_the_row(&world, row));
    world.press_at(1, (first, &[]));
    world.drag_to((last, &[]));

    world.press_and_let_go(named(ESCAPE));
    world.let_go_at(1, (last, &[]));

    assert!(are_open(&world));
    assert_eq!(changes(&world), NO_CHANGE);
}

#[test]
fn copying_and_pasting_over_the_settings_do_nothing() {
    let mut world = started_with(tabs(1), &[]);
    world.show(10, &["word"]);
    let area = world.area_of_the_terminal(0);
    let on_the_word = Point {
        x: area.x + CELL.width / 2.0,
        y: area.y + CELL.height / 2.0,
    };
    world.click(2, (on_the_word, &[]));
    assert!(world.session.app.scene.terminals[0].selection.is_some());
    press_the_key_of_the_settings(&mut world);
    world.forget();

    for key in ["c", "v"] {
        world.press_and_let_go(command(key));
    }
    for item in [MenuItem::Copy, MenuItem::Paste] {
        world.tell(Told::Chosen(item.number()));
    }

    assert_eq!(world.copied(), [""; 0]);
    let asks = |order: &Order| matches!(order, Order::ReadTheClipboard { .. });
    assert!(!world.orders.iter().any(asks));
    assert_eq!(world.typed(10), "");
    assert!(are_open(&world));
}
