#![cfg(test)]

use super::shown::{
    opened_with, press_in, press_the_key_of_the_settings, shown_in, started_with, text_of_the_file,
};
use crate::pressed_keys::command;
use crate::world::{World, tabs};

const NAME: &str = "글자 크기";
const LARGER: &str = "크게";
const SMALLER: &str = "작게";
const SETS_15_AND_SAVES_16: &str = "
(define-command 'draw-at-15 (lambda () (set-font-size! 15)))
(define-command 'save-16 (lambda () (save-option :font-size 16)))
(bind-key \"cmd+g\" 'draw-at-15)
(bind-key \"cmd+e\" 'save-16)";

fn size_in_the_row(world: &World) -> String {
    shown_in(world, NAME).remove(0)
}

fn drawn_size(world: &World) -> String {
    world.session.app.fonts.size().to_string()
}

#[test]
fn each_click_steps_the_size_of_the_row_and_of_the_terminals() {
    let mut world = opened_with(tabs(1), &[]);
    for (words, size) in [(LARGER, "15"), (LARGER, "16"), (SMALLER, "15")] {
        press_in(&mut world, NAME, words);
        assert_eq!([size_in_the_row(&world), drawn_size(&world)], [size, size]);
    }
}

#[test]
fn a_step_goes_on_from_the_size_that_a_key_gave_the_window() {
    let mut world = started_with(tabs(1), &[]);
    for _ in 14..20 {
        world.press_and_let_go(command("="));
    }
    press_the_key_of_the_settings(&mut world);
    assert_eq!(size_in_the_row(&world), "20");

    press_in(&mut world, NAME, LARGER);
    assert_eq!([size_in_the_row(&world), drawn_size(&world)], ["21", "21"]);
    assert!(text_of_the_file(&world, "settings.scm").contains(":font-size 21"));

    world.press_and_let_go(command("0"));
    assert_eq!([size_in_the_row(&world), drawn_size(&world)], ["21", "21"]);
}

#[test]
fn a_size_at_its_end_stays() {
    for (words, size) in [(LARGER, "72"), (SMALLER, "6")] {
        let chosen = format!("(set-options! :font-size {size})");
        let mut world = opened_with(tabs(1), &[("settings.scm", chosen.as_str())]);
        press_in(&mut world, NAME, words);
        assert_eq!([size_in_the_row(&world), drawn_size(&world)], [size, size]);
    }
}

#[test]
fn a_saved_size_ends_that_of_the_window_also_when_the_option_had_it_already() {
    let files = [
        ("init.scm", SETS_15_AND_SAVES_16),
        (
            "settings.scm",
            "(set-options! :new-tab-folder \"~/\" :font-size 16)",
        ),
    ];
    let mut world = started_with(tabs(1), &files);
    world.press_and_let_go(command("g"));
    assert_eq!(drawn_size(&world), "15");
    world.press_and_let_go(command("e"));
    assert_eq!(drawn_size(&world), "16");
}

#[test]
fn a_size_that_a_file_sets_is_shown_in_place_of_that_of_the_window() {
    let mut world = started_with(tabs(1), &[("init.scm", "(set-options! :font-size 15)")]);
    for _ in 15..18 {
        world.press_and_let_go(command("="));
    }
    assert_eq!(drawn_size(&world), "18");
    press_the_key_of_the_settings(&mut world);
    assert_eq!(shown_in(&world, NAME), ["init.scm에서 정한 값이에요: 15"]);
}
