#![cfg(test)]

use hanji_window::clipboard::bytes_of;
use winsafe::co;

use super::keys_of_cmd::{
    shows_a_field_over_the_terminal, shows_a_raised_background_over_the_terminal,
};
use super::name_field::opens_the_field_of_the_name;
use super::person::{CMD, Person};
use super::program::{is_ready, line_that_runs_it_in_a_tab};
use super::tab::Tab;
use crate::clipboard_of_windows::{alone_at_the_clipboard, put, text_now};
use crate::keyboard::{A, C, CONTROL, ENTER, LEFT_ARROW, SHIFT};
use crate::stage::wait_until;
use crate::strokes::{send, strike, strike_the_extended};

const ESCAPE: u16 = 0x01;
const BACKSPACE: u16 = 0x0E;
const P: u16 = 0x19;
const F: u16 = 0x21;
const Z: u16 = 0x2C;
const Y: u16 = 0x15;
const X: u16 = 0x2D;
const V: u16 = 0x2F;
const HOME: u16 = 0x47;
const RIGHT_ARROW: u16 = 0x4D;
const END: u16 = 0x4F;
const INSERT: u16 = 0x52;
const DELETE: u16 = 0x53;
const ANOTHER_TEXT: &str = "copied-before";

type Keys = fn(&Person);

fn strikes_the_extended_with(person: &Person, held: &[u16], scan_code: u16) {
    person.strikes_while_holding(held, || strike_the_extended(scan_code));
}

fn until_the_field_is_pasted_into(person: &Person, pastes: impl FnOnce()) {
    let before = person.picture_at_rest();
    pastes();
    person.until_the_window_shows("the pasted text", |picture| *picture != before);
}

pub fn until_the_clipboard_holds(text: &str) {
    wait_until(text, || text_now().as_deref() == Some(text));
}

fn put_another_text() {
    put(&[(co::CF::UNICODETEXT, &bytes_of(ANOTHER_TEXT))]);
}

fn over_a_program_that_reads(name: &str, test: impl FnOnce(&Person, &mut Tab)) {
    let mut person = Person::at_the_keyboard(name);
    let clipboard = alone_at_the_clipboard();
    put_another_text();
    let line = line_that_runs_it_in_a_tab();
    person.stage.configures("hanjirc", &line);
    let mut tab = person.opens_hanji();
    tab.until_the_row_of_the_prompt("a program that reads", is_ready);
    test(&person, &mut tab);
    drop(clipboard);
}

fn expect_that_the_program_read_nothing((person, tab): (&Person, &mut Tab)) {
    person.types("e");
    tab.until_the_row_of_the_prompt("e alone", |row| row == "e");
}

pub fn opens_the_find_bar(person: &Person) {
    person.strikes_with(CMD, F);
    person.until_the_window_shows("the find bar", shows_a_field_over_the_terminal);
}

fn opens_the_palette(person: &Person) {
    person.strikes_with(CMD, P);
    person.until_the_window_shows(
        "the command palette",
        shows_a_raised_background_over_the_terminal,
    );
}

fn leaves_the_field(person: &Person) {
    person.strikes(|| strike(ESCAPE));
    person.until_the_window_shows("no field", |picture| {
        !shows_a_field_over_the_terminal(picture)
            && !shows_a_raised_background_over_the_terminal(picture)
    });
}

fn holds_the_left_arrow_with_control(person: &Person) {
    person.strikes_while_holding(&[CONTROL], || {
        let extended = co::KEYEVENTF::SCANCODE | co::KEYEVENTF::EXTENDEDKEY;
        for _ in 0..3 {
            send(LEFT_ARROW, extended);
        }
        send(LEFT_ARROW, extended | co::KEYEVENTF::KEYUP);
    });
    person.types("a");
}

#[test]
fn control_selects_copies_cuts_and_takes_back_in_each_field_that_a_key_opens() {
    let fields: [Keys; 3] = [
        opens_the_field_of_the_name,
        opens_the_find_bar,
        opens_the_palette,
    ];
    over_a_program_that_reads("control-in-each-field", |person, tab| {
        for opens in fields {
            opens(person);
            person.types("1234");
            person.strikes_with(&[CONTROL], A);
            person.strikes_with(&[CONTROL], C);
            until_the_clipboard_holds("1234");

            put_another_text();
            person.strikes_with(&[CONTROL], X);
            until_the_clipboard_holds("1234");
            put_another_text();
            person.strikes_with(&[CONTROL], Z);
            person.strikes_with(&[CONTROL], Y);
            person.strikes_with(&[CONTROL], Z);
            person.strikes_with(&[CONTROL], X);
            until_the_clipboard_holds("1234");
            until_the_field_is_pasted_into(person, || person.strikes_with(&[CONTROL], V));
            put_another_text();
            person.strikes_with(&[CONTROL], A);
            person.strikes_with(&[CONTROL], C);
            until_the_clipboard_holds("1234");
            put_another_text();
            leaves_the_field(person);
        }
        expect_that_the_program_read_nothing((person, tab));
    });
}

#[test]
fn a_text_is_carried_from_the_palette_to_the_name_of_a_tab() {
    over_a_program_that_reads("text-between-two-fields", |person, tab| {
        opens_the_palette(person);
        person.types("drawer");
        person.strikes_with(&[CONTROL], A);
        person.strikes_with(&[CONTROL], X);
        until_the_clipboard_holds("drawer");
        leaves_the_field(person);

        opens_the_field_of_the_name(person);
        until_the_field_is_pasted_into(person, || person.strikes_with(&[CONTROL], V));
        person.strikes(|| strike(ENTER));

        tab.until_its_name_is("drawer");
    });
}

#[test]
fn control_moves_selects_and_deletes_in_a_name() {
    let words_and_sides: Keys = |person| {
        strikes_the_extended_with(person, &[CONTROL], LEFT_ARROW);
        person.strikes_with(&[CONTROL], BACKSPACE);
        strikes_the_extended_with(person, &[CONTROL], HOME);
        strikes_the_extended_with(person, &[CONTROL], DELETE);
    };
    let on_to_the_next_word: Keys = |person| {
        strikes_the_extended_with(person, &[CONTROL], HOME);
        strikes_the_extended_with(person, &[CONTROL], RIGHT_ARROW);
        strikes_the_extended_with(person, CMD, RIGHT_ARROW);
        strikes_the_extended_with(person, CMD, RIGHT_ARROW);
        person.types("a");
    };
    let to_the_start_with_shift: Keys = |person| {
        strikes_the_extended_with(person, CMD, HOME);
        person.types("b");
    };
    let to_the_end: Keys = |person| {
        strikes_the_extended_with(person, &[CONTROL], HOME);
        strikes_the_extended_with(person, &[CONTROL], END);
        person.types("c");
    };
    let to_the_end_with_shift: Keys = |person| {
        strikes_the_extended_with(person, &[CONTROL], HOME);
        strikes_the_extended_with(person, CMD, END);
        person.types("d");
    };
    let keys_of_insert: Keys = |person| {
        person.strikes_with(&[CONTROL], A);
        strikes_the_extended_with(person, &[CONTROL], INSERT);
        person.strikes(|| strike_the_extended(END));
        until_the_field_is_pasted_into(person, || {
            strikes_the_extended_with(person, &[SHIFT], INSERT);
        });
    };
    over_a_program_that_reads("control-in-a-name", |person, tab| {
        for (keys, name) in [
            (words_and_sides, "login"),
            (on_to_the_next_word, "fix a"),
            (to_the_start_with_shift, "b"),
            (to_the_end, "fix the loginc"),
            (to_the_end_with_shift, "d"),
            (holds_the_left_arrow_with_control, "afix the login"),
            (keys_of_insert, "fix the loginfix the login"),
        ] {
            opens_the_field_of_the_name(person);
            person.types("fix the login");
            keys(person);
            person.strikes(|| strike(ENTER));
            tab.until_its_name_is(name);
        }
        expect_that_the_program_read_nothing((person, tab));
    });
}

#[test]
fn control_and_shift_are_cmd_in_a_name() {
    over_a_program_that_reads("cmd-in-a-name", |person, tab| {
        opens_the_field_of_the_name(person);
        person.types("fix the login");
        for scan_code in [A, C, X] {
            person.strikes_with(CMD, scan_code);
        }
        until_the_clipboard_holds("fix the login");
        until_the_field_is_pasted_into(person, || person.strikes_with(CMD, V));
        person.types("s");
        person.strikes(|| strike(ENTER));
        tab.until_its_name_is("fix the logins");
        expect_that_the_program_read_nothing((person, tab));
    });
}

#[test]
fn control_with_the_keys_of_a_field_goes_to_the_program_where_no_field_is_open() {
    over_a_program_that_reads("control-in-a-terminal", |person, tab| {
        for scan_code in [A, C, V, X, Z, Y] {
            person.strikes_with(&[CONTROL], scan_code);
        }
        person.strikes_with(CMD, Z);
        tab.until_the_row_of_the_prompt("six bytes", |row| row == "<1><3><22><24><26><25>");

        strikes_the_extended_with(person, &[CONTROL], LEFT_ARROW);

        tab.until_the_row_of_the_prompt("an arrow", |row| row == "<27>[1;5D");
    });
}

#[test]
fn a_key_that_the_files_of_the_user_bind_edits_the_field_and_opens_a_tab_without_one() {
    let mut person = Person::at_the_keyboard("bound-key-in-a-field");
    let clipboard = alone_at_the_clipboard();
    put_another_text();
    person.stage.runs_cmd_with_the_lines("bind ctrl+a new-tab");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    opens_the_palette(&person);
    person.types("ab");
    person.strikes_with(&[CONTROL], A);
    person.strikes_with(&[CONTROL], C);
    until_the_clipboard_holds("ab");
    assert_eq!(tab.count_of_the_tabs(), 1);
    leaves_the_field(&person);

    person.strikes_with(&[CONTROL], A);

    person.until_the_shown_tab_is(1);
    drop(clipboard);
}
