#![cfg(test)]

use super::palette::{
    NAME_OF_THE_FIELD, opened_with_the_init, press_the_key_of_the_palette, text_of_the_field,
};
use crate::as_shipped::click_the_button;
use crate::drawn::{area, fills_of, labels, last_picture, opaque};
use crate::names::field;
use crate::pressed_keys::{BACKSPACE, command, named};
use crate::settings::shown::started_with;
use crate::world::{World, tabs};

const PALETTE_OF_THE_USER: &str = r##"
(define-part :command-palette
  (lambda (view palette)
    (column :width 300 :background "#abcdef"
      (text :height 40 :find-field #t :size 20 :color "#ff0000" "무엇을 할까요?")
      (text :height 20 :label "둘째 탭" :on-click '(select-tab-at 2) "명령"))))"##;
const FIND_BAR_OF_THE_USER: &str = r#"
(define-part :find-bar
  (lambda (view search)
    (row :height 40 (text :grow 1 :find-field #t "무엇을 할까요?"))))"#;
const WORDS: &str = "무엇을 할까요?";

fn opened() -> World {
    opened_with_the_init_without_a_check(PALETTE_OF_THE_USER)
}

fn opened_with_the_init_without_a_check(init: &str) -> World {
    let mut world = started_with(tabs(2), &[("init.scm", init)]);
    press_the_key_of_the_palette(&mut world);
    world
}

fn draws(world: &World, wanted: &str) -> bool {
    let drawn = labels(last_picture(world)).into_iter();
    drawn.map(|(_, text)| text).any(|text| text == wanted)
}

#[test]
fn a_palette_of_the_user_stands_as_wide_and_as_high_as_its_node() {
    let world = opened();

    let whole = area((250.0, 72.0), (300.0, 60.0));
    let ground = opaque(0xab, 0xcd, 0xef);
    assert_eq!(fills_of(last_picture(&world), whole), [ground]);
}

#[test]
fn a_click_on_a_node_runs_its_command_with_its_value_after_the_palette_closed() {
    let mut world = opened();

    click_the_button(&mut world, "둘째 탭");

    assert_eq!(field(&world), None);
    assert_eq!(world.shown_tab(), Some(2));
}

#[test]
fn the_field_has_the_size_and_the_colour_of_its_text() {
    let mut world = opened();

    world.type_text("a");

    let field = field(&world).unwrap();
    assert_eq!(field.before, "a");
    assert_eq!(field.look.size.to_string(), "20");
    assert_eq!(field.color, opaque(0xff, 0, 0));
}

#[test]
fn an_empty_field_shows_the_words_of_its_text_until_something_is_in_it() {
    let mut palette = opened();
    let mut find_bar = started_with(tabs(1), &[("init.scm", FIND_BAR_OF_THE_USER)]);
    find_bar.press_and_let_go(command("f"));
    for world in [&mut palette, &mut find_bar] {
        assert!(draws(world, WORDS));
        assert!(field(world).unwrap().holds_nothing());

        world.type_text("a");
        assert!(!draws(world, WORDS));
        assert_eq!(text_of_the_field(world), "a");
        world.press_and_let_go(named(BACKSPACE));

        assert!(draws(world, WORDS));
    }
}

#[test]
fn a_letter_that_is_being_composed_stands_without_the_words() {
    let mut world = opened_with_the_init(tabs(1), "");
    assert!(draws(&world, NAME_OF_THE_FIELD));

    world.compose("ㅇ");

    assert!(!draws(&world, NAME_OF_THE_FIELD));
    assert_eq!(field(&world).unwrap().composition, "ㅇ");
}
