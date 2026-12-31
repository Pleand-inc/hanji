#![cfg(test)]

use hanji_configuration::pipe::told::Button;
use hanji_window::clipboard::bytes_of;
use winsafe::{HWND, co};

use super::person::Person;
use super::places::Point;
use crate::buttons::click;
use crate::clipboard_of_windows::{alone_at_the_clipboard, put};
use crate::keyboard::{ALT, ENTER, strike_with};
use crate::open_menus::{PLAIN, lines_of_the_menu};
use crate::stage::wait_until;
use crate::strokes::{strike, strike_the_extended};
use crate::windows_of_a_process::visible_windows_of;

const SPACE: u16 = 0x39;
const ESCAPE: u16 = 0x01;
const UP_ARROW: u16 = 0x48;
const PLACE_ON_THE_TITLE_BAR: Point = (700, -12);
const CLASS_OF_A_MENU: &str = "#32768";
const CHECKED: u32 = 8;
const COPIED: &str = "copied-for-the-menu";
const DEFAULT_CONFIGURATION: &str = "기본 설정 사용";
const FROM_BELOW_TO_EDITING: usize = 3;
const FROM_BELOW_TO_HANJI: usize = 5;
const FROM_BELOW_TO_THE_DEFAULT_CONFIGURATION: usize = 3;
const FROM_BELOW_TO_PASTING: usize = 3;
const FROM_BELOW_TO_THE_WINDOW: usize = 1;
const FROM_BELOW_TO_CLOSING: usize = 1;

fn open_menus_of(person: &Person) -> Vec<HWND> {
    visible_windows_of(person.process_of_the_window())
        .into_iter()
        .filter(|window| {
            window
                .GetClassName()
                .is_ok_and(|name| name == CLASS_OF_A_MENU)
        })
        .collect()
}

fn goes_up(person: &Person, steps: usize) {
    for _ in 0..steps {
        person.strikes(|| strike_the_extended(UP_ARROW));
    }
}

fn opens_a_menu_of_the_app(person: &Person, from_below: usize) -> HWND {
    person.strikes(|| strike_with(ALT, SPACE));
    wait_until("the menu of the window", || {
        open_menus_of(person).len() == 1
    });
    goes_up(person, from_below);
    person.strikes(|| strike(ENTER));
    wait_until("a menu of the app", || open_menus_of(person).len() == 2);
    open_menus_of(person).remove(0)
}

fn chooses(person: &Person, from_below: usize) {
    goes_up(person, from_below);
    person.strikes(|| strike(ENTER));
    wait_until("the end of the menus", || open_menus_of(person).is_empty());
}

fn leaves_the_menus(person: &Person) {
    person.strikes(|| strike(ESCAPE));
    person.strikes(|| strike(ESCAPE));
    wait_until("the end of the menus", || open_menus_of(person).is_empty());
}

pub fn opens_the_menu_at_the_title_bar(person: &Person) {
    person.points_at(PLACE_ON_THE_TITLE_BAR);
    click(Button::Right);
    wait_until("the menu at the title bar", || {
        open_menus_of(person).len() == 1
    });
}

pub fn pastes_from_the_menu(person: &Person) {
    opens_a_menu_of_the_app(person, FROM_BELOW_TO_EDITING);
    chooses(person, FROM_BELOW_TO_PASTING);
}

pub fn opens_and_leaves_a_menu_of_the_app(person: &Person) {
    opens_a_menu_of_the_app(person, FROM_BELOW_TO_EDITING);
    leaves_the_menus(person);
}

fn state_of_the_default_configuration(person: &Person) -> u32 {
    let menu = opens_a_menu_of_the_app(person, FROM_BELOW_TO_HANJI);
    let lines = lines_of_the_menu(&menu);
    leaves_the_menus(person);
    let mut states = lines.into_iter();
    let line = states.find(|(_, text)| text == DEFAULT_CONFIGURATION);
    line.unwrap().0
}

#[test]
fn an_item_of_the_menu_of_the_window_pastes_the_text_of_the_clipboard() {
    let mut person = Person::at_the_keyboard("pasted-by-the-menu");
    let clipboard = alone_at_the_clipboard();
    put(&[(co::CF::UNICODETEXT, &bytes_of(COPIED))]);
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    pastes_from_the_menu(&person);
    tab.until_its_prompt_ends_with(COPIED);
    drop(clipboard);
}

#[test]
fn the_item_that_closes_the_window_leaves_the_holder_with_its_tab() {
    let mut person = Person::at_the_keyboard("closed-by-the-menu");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.types_the_line("echo before-the-close");
    tab.until_it_has_the_line("before-the-close");
    let holder = person.stage.holder();
    opens_a_menu_of_the_app(&person, FROM_BELOW_TO_THE_WINDOW);
    goes_up(&person, FROM_BELOW_TO_CLOSING);
    person.strikes(|| strike(ENTER));
    person.waits_until_only_the_holder_runs();
    let mut tab = person.opens_hanji();
    tab.until_it_has_the_line("before-the-close");
    assert_eq!(person.stage.holder(), holder);
}

#[test]
fn the_menu_of_the_window_marks_the_default_configuration_after_it_was_chosen() {
    let mut person = Person::at_the_keyboard("marked-in-the-menu");
    person.opens_hanji().until_it_shows_a_prompt();
    assert_eq!(state_of_the_default_configuration(&person), PLAIN);
    opens_a_menu_of_the_app(&person, FROM_BELOW_TO_HANJI);
    chooses(&person, FROM_BELOW_TO_THE_DEFAULT_CONFIGURATION);
    wait_until("a mark at the default configuration", || {
        state_of_the_default_configuration(&person) == CHECKED
    });
}
