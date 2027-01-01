#![cfg(test)]

use hanji_configuration::pipe::shape::Point;
use hanji_protocol::screen::{Modes, MouseReports};

use super::palette::{
    NOTHING_IS_FOUND, is_open, on_the_row, opened_over, opened_with_the_init, write,
};
use super::running::{COUNTS_ITS_RUNS, count_of_the_runs};
use crate::as_shipped::middle_of;
use crate::drawn::{labels, last_picture};
use crate::names::field;
use crate::pressed_keys::command;
use crate::typing::{NO_CHANGE, changes};
use crate::world::{CELL, World, no_modes, tabs};

const ROW_UNDER_THE_PALETTE: u8 = 30;
const WORDS_IN_EACH_ROW: [&str; 40] = ["word another"; 40];

fn that_takes_the_mouse() -> Modes {
    Modes {
        mouse: MouseReports::Presses,
        ..no_modes()
    }
}

pub fn on_the_terminal_under_the_palette(world: &World) -> Point {
    let terminal = world.area_of_the_terminal(0);
    Point {
        x: terminal.x + CELL.width * 2.5,
        y: terminal.y + CELL.height * (f32::from(ROW_UNDER_THE_PALETTE) + 0.5),
    }
}

fn on_the_second_tab(world: &World) -> Point {
    let mut elements = world.elements().iter();
    let row = elements.find(|held| held.label == "탭 2").unwrap();
    Point {
        x: row.area.x + 20.0,
        ..middle_of(row.area)
    }
}

#[test]
fn a_press_beside_the_palette_closes_it_and_does_nothing_else() {
    for place in [on_the_second_tab, on_the_terminal_under_the_palette] {
        let mut world = opened_over(tabs(2));
        world.use_modes(10, that_takes_the_mouse());
        let point = place(&world);

        world.click(1, (point, &[]));

        assert!(!is_open(&world));
        assert_eq!(world.shown_tab(), Some(1));
        assert_eq!(changes(&world), NO_CHANGE);
        assert_eq!(world.typed(10), "");
    }
}

#[test]
fn a_press_on_a_place_without_a_command_leaves_the_palette_and_its_cursor() {
    let mut world = opened_over(tabs(1));
    write(&mut world, "zzz");
    let in_the_field = Point {
        x: field(&world).unwrap().area.x + 1.0,
        ..middle_of(field(&world).unwrap().area)
    };
    let drawn = labels(last_picture(&world));
    let sentence = drawn.iter().find(|(_, text)| *text == NOTHING_IS_FOUND);
    let on_the_sentence = middle_of(sentence.unwrap().0);

    for point in [in_the_field, on_the_sentence] {
        world.click(1, (point, &[]));

        assert!(is_open(&world));
        assert_eq!(field(&world).unwrap().before, "zzz");
    }
}

#[test]
fn the_second_click_of_a_double_click_on_a_row_reaches_nothing() {
    let mut world = opened_with_the_init(tabs(1), COUNTS_ITS_RUNS);
    world.use_modes(10, that_takes_the_mouse());
    write(&mut world, "세기");
    let point = on_the_row(&world, "세기");

    world.click(1, (point, &[]));
    world.click(2, (point, &[]));

    assert!(!is_open(&world));
    assert_eq!(count_of_the_runs(&world), 1);
    assert_eq!(world.typed(10), "");
}

#[test]
fn a_double_click_on_a_word_beside_the_palette_selects_nothing() {
    let mut world = opened_over(tabs(1));
    world.show(10, &WORDS_IN_EACH_ROW);
    let point = on_the_terminal_under_the_palette(&world);

    world.click(1, (point, &[]));
    world.click(2, (point, &[]));
    assert!(!is_open(&world));
    world.press_and_let_go(command("c"));
    assert_eq!(world.copied(), [""; 0]);

    world.click(1, (point, &[]));
    world.click(2, (point, &[]));
    assert_eq!(world.copied(), ["word"]);
}
