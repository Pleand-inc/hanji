#![cfg(test)]

use hanji_configuration::pipe::elements::Element;
use hanji_configuration::pipe::picture::Item;
use hanji_configuration::pipe::shape::{Area, Size};

use super::palette::{
    LAST, NEW_TAB, area_of_the_row, chosen, press_the_key_of_the_palette, press_times, rows,
    stands_at, write,
};
use crate::as_shipped::middle_of;
use crate::drawn::last_picture;
use crate::pressed_keys::DOWN;
use crate::settings::shown::started_with;
use crate::world::{World, tabs};

const WITHOUT_A_WIDTH: &str = "
(define-part :command-palette
  (lambda (view palette)
    (column :background \"#f6f6f8\" (text :height 50 :find-field #t \"\"))))";
const WIDE: (f32, f32) = (1_200.0, 800.0);
const SMALL: (f32, f32) = (500.0, 320.0);
const NO_TAB: &str = "열린 탭이 없어요";
const TITLE_OF_A_ROW: &str = "다른 폴더에서 새 탭…";

fn in_a_window_of((width, height): (f32, f32), files: &[(&str, &str)]) -> World {
    let mut world = started_with(tabs(2), files);
    world.change_the_window(|window| window.size = Size { width, height });
    world.settle();
    world
}

fn areas(elements: &[Element]) -> Vec<(String, Area)> {
    elements
        .iter()
        .map(|held| (held.label.clone(), held.area))
        .collect()
}

fn place_in_the_picture(world: &World, wanted: &str) -> usize {
    let mut items = last_picture(world).items.iter();
    let place = items.position(|item| matches!(item, Item::Label { text, .. } if text == wanted));
    place.unwrap_or_else(|| panic!("{wanted}"))
}

#[test]
fn the_palette_stands_in_the_middle_of_a_wide_window_and_moves_nothing() {
    let mut world = in_a_window_of(WIDE, &[]);
    let before = areas(world.elements());
    let terminal = world.area_of_the_terminal(0);

    press_the_key_of_the_palette(&mut world);

    assert!(stands_at(&world, (320.0, 72.0), (560.0, 344.0)));
    assert!(areas(world.elements()).starts_with(&before));
    assert_eq!(world.area_of_the_terminal(0), terminal);
    write(&mut world, "zzz");
    assert!(stands_at(&world, (320.0, 72.0), (560.0, 92.0)));
}

#[test]
fn the_palette_keeps_its_distance_from_the_edges_of_a_small_window() {
    let mut world = in_a_window_of(SMALL, &[]);

    press_the_key_of_the_palette(&mut world);

    assert!(stands_at(&world, (24.0, 72.0), (452.0, 224.0)));
    assert_eq!(rows(&world)[0], NEW_TAB);
    press_times(&mut world, (DOWN, 40));
    assert_eq!(rows(&world).last(), Some(&LAST));
}

#[test]
fn a_palette_that_asks_for_no_width_is_as_wide_as_the_window_lets_it() {
    let mut world = in_a_window_of(WIDE, &[("init.scm", WITHOUT_A_WIDTH)]);

    press_the_key_of_the_palette(&mut world);

    assert!(stands_at(&world, (24.0, 72.0), (1_152.0, 50.0)));
}

#[test]
fn the_palette_lies_over_the_text_and_the_button_of_a_window_without_a_tab() {
    let mut world = in_a_window_of(SMALL, &[]);
    world.tell_the_tabs(Vec::new());
    let mut elements = world.elements().iter().rev();
    let button = elements.find(|held| held.label == NEW_TAB).unwrap();
    let on_the_button = middle_of(button.area);

    press_the_key_of_the_palette(&mut world);

    assert!(place_in_the_picture(&world, NO_TAB) < place_in_the_picture(&world, TITLE_OF_A_ROW));
    world.move_to((on_the_button, &[]));
    let row = chosen(&world).unwrap();
    assert!(area_of_the_row(&world, row).holds(on_the_button), "{row}");
}
