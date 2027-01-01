#![cfg(test)]

use std::thread;
use std::time::Duration;

use hanji_configuration::pipe::told::Button;
use hanji_window::clipboard::bytes_of;
use winsafe::{HwKbMouse, KEYBDINPUT, SendInput, co};

use super::keys_of_a_field::{opens_the_find_bar, until_the_clipboard_holds};
use super::menus::{
    opens_and_leaves_a_menu_of_the_app, opens_the_menu_at_the_title_bar, pastes_from_the_menu,
};
use super::name_field::{
    has_a_line_under_the_start_of_the_first_name, opens_the_field_of_the_name,
    part_below_the_first_tab,
};
use super::other_window::OtherWindow;
use super::person::{CMD, CMD_AND_SHIFT, Person, bring_to_the_front};
use super::places::{Cells, point_on_the_tab};
use super::tab::Tab;
use crate::buttons::click;
use crate::clipboard_of_windows::{alone_at_the_clipboard, put};
use crate::keyboard::{A, C, CONTROL, ENTER};
use crate::strokes::{strike, strike_the_extended};

const ESCAPE: u16 = 0x01;
const BACKSPACE: u16 = 0x0E;
const R: u16 = 0x13;
const V: u16 = 0x2F;
const UP_ARROW: u16 = 0x48;
const END: u16 = 0x4F;
const TIME_UNTIL_THE_INPUT_METHOD_IS_READY: Duration = Duration::from_millis(800);
const TIME_BETWEEN_TWO_KEYS: Duration = Duration::from_millis(250);
const CELLS_OF_A_SYLLABLE: usize = 2;
const KEYS_OF_AN: &str = "dks";
const KEYS_OF_HAN: &str = "gks";
const KEYS_OF_HANA: &str = "gksk";
const KEYS_OF_HANAN: &str = "gksks";
const KEYS_OF_HANGUL: &str = "gksrmf";
const KEYS_OF_HANGUK: &str = "gksrnr";
const KEYS_OF_GUK: &str = "rnr";

type EndOfAWord = fn(&Person, &Tab);

fn strike_the_key(name: co::VK) {
    for flags in [co::KEYEVENTF::default(), co::KEYEVENTF::KEYUP] {
        let input = HwKbMouse::Kb(KEYBDINPUT {
            wVk: name,
            wScan: 0,
            dwFlags: flags,
            time: 0,
            dwExtraInfo: 0,
        });
        assert_eq!(SendInput(&[input]).unwrap(), 1);
    }
}

fn turns_to_hangul(person: &Person) {
    thread::sleep(TIME_UNTIL_THE_INPUT_METHOD_IS_READY);
    person.strikes(|| strike_the_key(co::VK::HANGUL));
    thread::sleep(TIME_UNTIL_THE_INPUT_METHOD_IS_READY);
}

fn types_slowly(person: &Person, keys: &str) {
    for key in keys.chars() {
        person.types(&key.to_string());
        thread::sleep(TIME_BETWEEN_TWO_KEYS);
    }
}

fn strikes_slowly(person: &Person, scan_code: u16) {
    person.strikes(|| strike(scan_code));
    thread::sleep(TIME_BETWEEN_TWO_KEYS);
}

fn cells_from_the_cursor(tab: &Tab) -> Cells {
    let cursor = tab.cursor();
    let column = usize::from(cursor.column);
    Cells {
        row: usize::from(cursor.row),
        columns: column..column + CELLS_OF_A_SYLLABLE,
    }
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn finished_syllables_are_at_the_prompt() {
    let mut person = Person::at_the_keyboard("syllables");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_HANGUL);
    person.types(" ");

    tab.until_the_row_of_the_prompt("한글", |row| row.ends_with(">한글"));
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn enter_finishes_the_syllable_before_the_command_runs() {
    let mut person = Person::at_the_keyboard("enter-after-a-syllable");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    person.types("echo ");
    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_HAN);
    person.strikes(|| strike(ENTER));

    tab.until_it_has_the_line("한");
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn a_syllable_in_work_stands_underlined_at_the_cursor_and_only_the_one_before_it_is_sent() {
    let mut person = Person::at_the_keyboard("syllable-in-work");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    let of_the_first = cells_from_the_cursor(&tab);

    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_HAN);
    person.until_the_window_shows("a line under the first syllable", |picture| {
        of_the_first.have_a_line_under_them(picture)
    });
    tab.until_it_shows_a_prompt();

    types_slowly(&person, KEYS_OF_HANA.trim_start_matches(KEYS_OF_HAN));
    tab.until_the_row_of_the_prompt("하", |row| row.ends_with(">하"));
    let of_the_second = cells_from_the_cursor(&tab);
    person.until_the_window_shows("a line under the second syllable alone", |picture| {
        of_the_second.have_a_line_under_them(picture)
            && !of_the_first.have_a_line_under_them(picture)
    });
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn a_syllable_in_work_shows_the_letters_that_it_shows_when_it_was_sent() {
    let mut person = Person::at_the_keyboard("letters-in-work");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    let of_the_syllable = cells_from_the_cursor(&tab);

    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_HAN);
    let in_work = of_the_syllable.letters_in(&person.picture_at_rest());
    person.types(" ");
    tab.until_the_row_of_the_prompt("한", |row| row.ends_with(">한"));

    person.until_the_window_shows("the letters that it showed in work", |picture| {
        of_the_syllable.letters_in(picture) == in_work
            && !of_the_syllable.have_a_line_under_them(picture)
    });
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn a_last_letter_moves_to_the_next_syllable() {
    let mut person = Person::at_the_keyboard("moved-letter");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_HANAN);
    person.types(" ");

    tab.until_the_row_of_the_prompt("하난", |row| row.ends_with(">하난"));
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn backspace_takes_the_letters_of_a_syllable_back_and_then_what_stands_before_it() {
    let mut person = Person::at_the_keyboard("letters-taken-back");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.types("ab");
    tab.until_the_row_of_the_prompt("ab", |row| row.ends_with(">ab"));
    let of_the_syllable = cells_from_the_cursor(&tab);

    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_AN);
    for _ in 1..KEYS_OF_AN.len() {
        strikes_slowly(&person, BACKSPACE);
        assert!(of_the_syllable.have_a_line_under_them(&person.picture_at_rest()));
    }
    strikes_slowly(&person, BACKSPACE);
    person.until_the_window_shows("no line under a syllable", |picture| {
        !of_the_syllable.have_a_line_under_them(picture)
    });
    tab.until_the_row_of_the_prompt("ab", |row| row.ends_with(">ab"));

    strikes_slowly(&person, BACKSPACE);
    tab.until_the_row_of_the_prompt("a", |row| row.ends_with(">a"));
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn a_press_on_another_tab_sends_the_syllable_in_work_to_the_tab_where_it_began() {
    let mut person = Person::at_the_keyboard("syllable-and-another-tab");
    let [mut first, mut second] = person.opens_hanji_with_two_tabs();

    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_HAN);
    person.points_at(point_on_the_tab(0));
    click(Button::Left);
    person.until_the_shown_tab_is(0);
    second.until_the_row_of_the_prompt("한", |row| row.ends_with(">한"));

    types_slowly(&person, KEYS_OF_HANAN);
    person.types(" ");
    first.until_the_row_of_the_prompt("하난", |row| row.ends_with(">하난"));
    second.until_the_row_of_the_prompt("한", |row| row.ends_with(">한"));
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn a_window_that_is_in_front_again_composes_from_the_first_letter() {
    let mut person = Person::at_the_keyboard("syllable-after-another-window");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_HAN);

    let other = OtherWindow::in_front();
    tab.until_the_row_of_the_prompt("한", |row| row.ends_with(">한"));
    drop(other);
    bring_to_the_front(person.process_of_the_window());
    thread::sleep(TIME_UNTIL_THE_INPUT_METHOD_IS_READY);

    let of_the_syllable = cells_from_the_cursor(&tab);
    types_slowly(&person, KEYS_OF_HAN);
    person.until_the_window_shows("a line under the syllable", |picture| {
        of_the_syllable.have_a_line_under_them(picture)
    });
    person.types(" ");
    tab.until_the_row_of_the_prompt("한한", |row| row.ends_with(">한한"));
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn a_paste_comes_after_the_syllable_in_work() {
    let mut person = Person::at_the_keyboard("syllable-and-a-paste");
    let clipboard = alone_at_the_clipboard();
    put(&[(co::CF::UNICODETEXT, &bytes_of("ab"))]);
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_HAN);
    person.strikes_with(CMD, V);

    tab.until_the_row_of_the_prompt("한ab", |row| row.ends_with(">한ab"));

    types_slowly(&person, KEYS_OF_HAN);
    pastes_from_the_menu(&person);

    tab.until_the_row_of_the_prompt("한ab한ab", |row| row.ends_with(">한ab한ab"));
    drop(clipboard);
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn control_with_a_selects_the_syllable_in_work_of_a_field_too() {
    let mut person = Person::at_the_keyboard("syllable-and-control-in-a-field");
    let clipboard = alone_at_the_clipboard();
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    opens_the_find_bar(&person);

    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_HAN);
    person.strikes_with(&[CONTROL], A);
    person.strikes_with(&[CONTROL], C);
    until_the_clipboard_holds("한");

    turns_to_hangul(&person);
    person.types("a");
    person.strikes_with(&[CONTROL], A);
    person.strikes_with(&[CONTROL], C);
    until_the_clipboard_holds("a");
    drop(clipboard);
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn the_key_that_renames_a_tab_leaves_the_syllable_in_work_at_the_prompt() {
    let mut person = Person::at_the_keyboard("syllable-and-a-name");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_HAN);
    person.strikes_with(CMD_AND_SHIFT, R);
    tab.until_the_row_of_the_prompt("한", |row| row.ends_with(">한"));
    types_slowly(&person, KEYS_OF_HANAN);
    person.strikes(|| strike(ENTER));

    tab.until_its_name_is("하난");
    tab.until_the_row_of_the_prompt("한", |row| row.ends_with(">한"));
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn a_key_that_opens_a_tab_sends_the_syllable_in_work_to_the_tab_before_it() {
    let mut person = Person::at_the_keyboard("syllable-and-a-new-tab");
    let mut first = person.opens_hanji();
    first.until_it_shows_a_prompt();

    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_HAN);
    let mut second = person.opens_a_tab(1);

    first.until_the_row_of_the_prompt("한", |row| row.ends_with(">한"));
    second.until_it_shows_a_prompt();
}

fn opens_the_list_of_the_hanja_of_hanguk(person: &Person, tab: &mut Tab) -> Cells {
    turns_to_hangul(person);
    types_slowly(person, KEYS_OF_HANGUK);
    tab.until_the_row_of_the_prompt("한", |row| row.ends_with(">한"));
    opens_the_list_of_the_hanja(person, tab)
}

fn opens_the_list_of_the_hanja(person: &Person, tab: &Tab) -> Cells {
    let of_the_last_syllable = cells_from_the_cursor(tab);
    assert!(of_the_last_syllable.have_only_ground_below_them(&person.picture_at_rest()));

    person.strikes(|| strike_the_key(co::VK::HANJA));
    person.until_the_window_shows("the list of the hanja below the word", |picture| {
        !of_the_last_syllable.have_only_ground_below_them(picture)
    });
    thread::sleep(TIME_UNTIL_THE_INPUT_METHOD_IS_READY);
    of_the_last_syllable
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn a_word_from_the_list_of_the_hanja_takes_the_place_of_the_sent_syllable_too() {
    let mut person = Person::at_the_keyboard("hanja");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    opens_the_list_of_the_hanja_of_hanguk(&person, &mut tab);
    tab.until_it_shows_a_prompt();
    person.types("1");

    tab.until_the_row_of_the_prompt("寒國", |row| row.ends_with(">寒國"));
}

fn types_a_space(person: &Person, _: &Tab) {
    types_slowly(person, " ");
}

fn presses_the_end_key(person: &Person, _: &Tab) {
    person.strikes(|| strike_the_extended(END));
}

fn presses_in_the_terminal(person: &Person, tab: &Tab) {
    person.points_at(cells_from_the_cursor(tab).left_of_the_first());
    click(Button::Left);
}

fn opens_the_menus_and_leaves_them(person: &Person, _: &Tab) {
    opens_and_leaves_a_menu_of_the_app(person);
}

fn opens_the_field_of_the_name_and_leaves_it(person: &Person, _: &Tab) {
    opens_the_field_of_the_name(person);
    strikes_slowly(person, ESCAPE);
}

fn goes_to_another_window_and_back(person: &Person, _: &Tab) {
    drop(OtherWindow::in_front());
    bring_to_the_front(person.process_of_the_window());
    thread::sleep(TIME_UNTIL_THE_INPUT_METHOD_IS_READY);
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn a_syllable_before_the_end_of_a_word_stays_when_the_next_one_gets_its_hanja() {
    let mut person = Person::at_the_keyboard("hanja-after-a-word");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    turns_to_hangul(&person);

    let ways: [(EndOfAWord, &str, &str); 6] = [
        (types_a_space, ">한", ">한 國"),
        (presses_the_end_key, ">한 國한", ">한 國한國"),
        (presses_in_the_terminal, ">한 國한國한", ">한 國한國한國"),
        (
            goes_to_another_window_and_back,
            ">한 國한國한國한",
            ">한 國한國한國한國",
        ),
        (
            opens_the_menus_and_leaves_them,
            ">한 國한國한國한國한",
            ">한 國한國한國한國한國",
        ),
        (
            opens_the_field_of_the_name_and_leaves_it,
            ">한 國한國한國한國한國한",
            ">한 國한國한國한國한國한國",
        ),
    ];
    for (ends_the_word, before, after) in ways {
        types_slowly(&person, KEYS_OF_HAN);
        ends_the_word(&person, &tab);
        tab.until_the_row_of_the_prompt(before, |row| row.ends_with(before));
        types_slowly(&person, KEYS_OF_GUK);
        opens_the_list_of_the_hanja(&person, &tab);
        types_slowly(&person, "1");
        tab.until_the_row_of_the_prompt(after, |row| row.ends_with(after));
    }
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn escape_closes_the_list_of_the_hanja_and_leaves_the_word_as_it_was_typed() {
    let mut person = Person::at_the_keyboard("no-hanja");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    let of_the_syllable = opens_the_list_of_the_hanja_of_hanguk(&person, &mut tab);
    person.strikes(|| strike(ESCAPE));
    person.until_the_window_shows("no list", |picture| {
        of_the_syllable.have_only_ground_below_them(picture)
    });
    tab.until_the_row_of_the_prompt("한국", |row| row.ends_with(">한국"));
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn an_arrow_in_the_list_of_the_hanja_brings_no_earlier_command_back() {
    let mut person = Person::at_the_keyboard("arrow-in-the-hanja");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.prints_the_line(&mut tab, "earlier");

    opens_the_list_of_the_hanja_of_hanguk(&person, &mut tab);
    person.strikes(|| strike_the_extended(UP_ARROW));
    thread::sleep(TIME_BETWEEN_TWO_KEYS);
    strikes_slowly(&person, ESCAPE);

    tab.until_the_row_of_the_prompt("한국", |row| row.ends_with(">한국"));
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn a_press_on_another_tab_closes_the_list_of_the_hanja() {
    let mut person = Person::at_the_keyboard("hanja-and-another-tab");
    let [_, mut second] = person.opens_hanji_with_two_tabs();

    let of_the_syllable = opens_the_list_of_the_hanja_of_hanguk(&person, &mut second);
    person.points_at(point_on_the_tab(0));
    click(Button::Left);

    person.until_the_shown_tab_is(0);
    person.until_the_window_shows("no list", |picture| {
        of_the_syllable.have_only_ground_below_them(picture)
    });
    second.until_the_row_of_the_prompt("한국", |row| row.ends_with(">한국"));
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn another_window_closes_the_list_of_the_hanja() {
    let mut person = Person::at_the_keyboard("hanja-and-another-window");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    let of_the_syllable = opens_the_list_of_the_hanja_of_hanguk(&person, &mut tab);
    let other = OtherWindow::in_front();

    tab.until_the_row_of_the_prompt("한국", |row| row.ends_with(">한국"));
    drop(other);
    bring_to_the_front(person.process_of_the_window());
    person.until_the_window_shows("no list", |picture| {
        of_the_syllable.have_only_ground_below_them(picture)
    });
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn a_menu_that_opens_closes_the_list_of_the_hanja() {
    let mut person = Person::at_the_keyboard("hanja-and-a-menu");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    let of_the_syllable = opens_the_list_of_the_hanja_of_hanguk(&person, &mut tab);
    opens_the_menu_at_the_title_bar(&person);

    person.until_the_window_shows("no list", |picture| {
        of_the_syllable.have_only_ground_below_them(picture)
    });
    tab.until_the_row_of_the_prompt("한국", |row| row.ends_with(">한국"));
    strikes_slowly(&person, ESCAPE);
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn enter_in_the_list_of_the_hanja_below_a_field_leaves_the_field_open() {
    let mut person = Person::at_the_keyboard("hanja-in-a-field");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    opens_the_field_of_the_name(&person);
    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_HANGUK);
    let without_a_list = part_below_the_first_tab(&person.picture_at_rest());

    person.strikes(|| strike_the_key(co::VK::HANJA));
    person.until_the_window_shows("the list of the hanja below the field", |picture| {
        part_below_the_first_tab(picture) != without_a_list
    });
    thread::sleep(TIME_UNTIL_THE_INPUT_METHOD_IS_READY);
    strikes_slowly(&person, ENTER);
    types_slowly(&person, "1");
    person.strikes(|| strike(ENTER));

    tab.until_its_name_is("寒國1");
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn the_key_of_the_hanja_opens_no_list_for_a_syllable_that_was_sent() {
    let mut person = Person::at_the_keyboard("hanja-of-a-sent-syllable");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_HAN);
    person.types(" ");
    tab.until_the_row_of_the_prompt("한", |row| row.ends_with(">한"));
    person.strikes(|| strike_the_key(co::VK::HANJA));
    thread::sleep(TIME_UNTIL_THE_INPUT_METHOD_IS_READY);
    assert!(cells_from_the_cursor(&tab).have_only_ground_below_them(&person.picture_at_rest()));

    types_slowly(&person, KEYS_OF_AN);
    person.types(" ");
    tab.until_the_row_of_the_prompt("한 안", |row| row.ends_with(">한 안"));
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn a_name_is_written_in_hangul_in_its_field() {
    let mut person = Person::at_the_keyboard("name-in-hangul");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    opens_the_field_of_the_name(&person);
    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_HAN);
    person.until_the_window_shows(
        "a line under the syllable in the field",
        has_a_line_under_the_start_of_the_first_name,
    );
    types_slowly(&person, KEYS_OF_HANGUL.trim_start_matches(KEYS_OF_HAN));
    person.strikes(|| strike(ENTER));

    tab.until_its_name_is("한글");
    tab.until_it_shows_a_prompt();
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn backspace_takes_one_letter_of_a_syllable_back_in_a_field() {
    let mut person = Person::at_the_keyboard("letters-taken-back-in-a-field");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    opens_the_field_of_the_name(&person);
    person.types("ab");
    turns_to_hangul(&person);
    types_slowly(&person, KEYS_OF_HAN);
    strikes_slowly(&person, BACKSPACE);
    person.strikes(|| strike(ENTER));

    tab.until_its_name_is("ab하");
}
