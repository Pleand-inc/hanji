#![cfg(test)]

use winsafe::co;

use hanji_window::clipboard::bytes_of;

use super::colors::ColorsOfTheWindow;
use super::person::{CMD, CMD_AND_SHIFT, Person};
use super::picture::Picture;
use super::program::{is_ready, line_that_runs_it_in_a_tab};
use super::tab::Tab;
use crate::clipboard_of_windows::{alone_at_the_clipboard, put};
use crate::keyboard::{CONTROL, HeldDown, SHIFT};
use crate::strokes::strike;

const DIGIT_1: u16 = 0x02;
const BACKSPACE: u16 = 0x0E;
const TAB: u16 = 0x0F;
const W: u16 = 0x11;
const P: u16 = 0x19;
const CLOSING_BRACKET: u16 = 0x1B;
const F: u16 = 0x21;
const Z: u16 = 0x2C;
const V: u16 = 0x2F;
const M: u16 = 0x32;
const COMMA: u16 = 0x33;
const AN_ADDRESS: &str = "https://example.com/page";
const SOUGHT: &str = "needle";
const PIXELS_OF_A_FIELD: usize = 1_000;
const PIXELS_OF_A_LINE: usize = 100;

pub fn shows_a_raised_background_over_the_terminal(picture: &Picture) -> bool {
    ColorsOfTheWindow::of(picture).is_some_and(|colors| {
        let of_the_terminals = picture.part(260..900, 60..600);
        let pixels = of_the_terminals.iter().flatten();
        let of_the_groups = pixels.filter(|color| **color == colors.group).count();
        of_the_groups > 640 * 540 / 4
    })
}

fn pixels_in_the_accent(picture: &Picture) -> usize {
    ColorsOfTheWindow::of(picture).map_or(0, |colors| {
        let of_the_terminals = picture.part(260..900, 60..600);
        let pixels = of_the_terminals.iter().flatten();
        pixels.filter(|color| **color == colors.accent).count()
    })
}

pub fn shows_a_field_over_the_terminal(picture: &Picture) -> bool {
    ColorsOfTheWindow::of(picture).is_some_and(|colors| {
        let over_the_terminal = picture.part(260..900, 0..40);
        let pixels = over_the_terminal.iter().flatten();
        pixels.filter(|color| **color == colors.shown_tab).count() > PIXELS_OF_A_FIELD
    })
}

#[test]
fn t_with_control_and_shift_opens_a_second_tab_and_shows_it() {
    let mut person = Person::at_the_keyboard("key-of-a-new-tab");
    let [first, mut second] = person.opens_hanji_with_two_tabs();

    person.types_the_line("echo typed-in-the-second-tab");

    second.until_it_has_the_line("typed-in-the-second-tab");
    assert_eq!(second.count_of_the_tabs(), 2);
    assert!(!first.lines().concat().contains("typed"));
}

#[test]
fn a_bracket_with_control_shift_and_alt_shows_the_tab_after_the_shown_one() {
    let mut person = Person::at_the_keyboard("key-of-cmd-with-shift");
    let [_, mut second] = person.opens_hanji_with_two_tabs();
    person.strikes_with(CMD, DIGIT_1);
    person.until_the_shown_tab_is(0);

    person.strikes_with(CMD_AND_SHIFT, CLOSING_BRACKET);

    person.until_the_shown_tab_is(1);
    person.types_the_line("echo typed-after-the-key");
    second.until_it_has_the_line("typed-after-the-key");
}

#[test]
fn m_with_control_and_shift_minimises_the_window() {
    let mut person = Person::at_the_keyboard("key-of-minimising");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    person.strikes_with(CMD, M);

    person.until_the_window_is_minimised();
}

#[test]
fn the_comma_with_control_and_shift_shows_a_raised_background_over_the_terminal() {
    let mut person = Person::at_the_keyboard("key-of-the-settings");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    person.strikes_with(CMD, COMMA);

    person.until_the_window_shows("the settings", shows_a_raised_background_over_the_terminal);
}

#[test]
fn p_with_control_and_shift_finds_a_command_by_its_name_and_return_runs_it() {
    let mut person = Person::at_the_keyboard("key-of-the-command-palette");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    person.strikes_with(CMD, P);
    person.until_the_window_shows(
        "the command palette",
        shows_a_raised_background_over_the_terminal,
    );
    person.types_the_line("newtab");

    person.until_the_shown_tab_is(1);
    assert_eq!(Tab::at(&person.stage, 1).count_of_the_tabs(), 2);
}

#[test]
fn tab_in_the_settings_draws_a_line_around_the_place_that_it_reached() {
    let mut person = Person::at_the_keyboard("key-that-moves-in-the-settings");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.strikes_with(CMD, COMMA);
    person.until_the_window_shows("the settings", shows_a_raised_background_over_the_terminal);
    let without_a_line = pixels_in_the_accent(&person.picture_at_rest());

    for _ in 0..2 {
        person.strikes(|| strike(TAB));
    }

    person.until_the_window_shows("the line of the keys", |picture| {
        pixels_in_the_accent(picture) > without_a_line + PIXELS_OF_A_LINE
    });
}

#[test]
fn a_key_of_cmd_that_nothing_takes_gives_the_program_no_byte() {
    let mut person = Person::at_the_keyboard("key-that-nothing-takes");
    let line = line_that_runs_it_in_a_tab();
    person.stage.configures("hanjirc", &line);
    let mut tab = person.opens_hanji();
    tab.until_the_row_of_the_prompt("a program that reads", is_ready);

    person.strikes_with(CMD, Z);
    person.types("a");

    tab.until_the_row_of_the_prompt("a alone", |row| row == "a");
}

#[test]
fn a_key_bound_to_cmd_and_opt_has_no_keys_on_windows() {
    let mut person = Person::at_the_keyboard("key-of-cmd-with-opt");
    person
        .stage
        .runs_cmd_with_the_lines("bind cmd+opt+w close-tab");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    person.strikes_with(CMD_AND_SHIFT, W);
    person.types_the_line("echo still-open");

    tab.until_it_has_the_line("still-open");
    assert_eq!(tab.count_of_the_tabs(), 1);
}

#[test]
fn v_with_control_and_shift_pastes_into_the_field_of_the_open_find_bar() {
    let mut person = Person::at_the_keyboard("key-in-the-find-bar");
    let clipboard = alone_at_the_clipboard();
    put(&[(co::CF::UNICODETEXT, &bytes_of(SOUGHT))]);
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.strikes_with(CMD, F);
    person.until_the_window_shows("the find bar", shows_a_field_over_the_terminal);
    let with_nothing = person.picture_at_rest();
    person.types(SOUGHT);
    person.until_the_window_shows("typed letters", |picture| *picture != with_nothing);
    let with_the_typed_text = person.picture_at_rest();
    for _ in SOUGHT.chars() {
        person.strikes(|| strike(BACKSPACE));
    }
    person.until_the_window_shows("an empty field", |picture| *picture == with_nothing);

    person.strikes_with(CMD, V);

    person.until_the_window_shows("the pasted text", |picture| *picture == with_the_typed_text);
    tab.until_it_shows_a_prompt();
    drop(clipboard);
}

#[test]
fn an_address_under_the_pointer_is_underlined_while_control_and_shift_are_held() {
    let mut person = Person::at_the_keyboard("address-under-the-pointer");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.types_the_line(&format!("echo {AN_ADDRESS}"));
    tab.until_it_has_the_line(AN_ADDRESS);
    let address = tab.cells_of_the_line(AN_ADDRESS);
    person.points_at(address.part(4..5).left_of_the_first());
    let without_the_keys = person.picture_at_rest();
    assert!(!address.have_a_line_under_them(&without_the_keys));

    let held = [CONTROL, SHIFT].map(HeldDown::from_now_on);
    person.until_the_window_shows("an underlined address", |picture| {
        address.have_a_line_under_them(picture)
    });
    drop(held);

    person.until_the_window_shows("the address without its line", |picture| {
        !address.have_a_line_under_them(picture)
    });
}
