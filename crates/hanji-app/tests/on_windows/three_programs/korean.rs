#![cfg(test)]

use std::thread;
use std::time::Duration;

use winsafe::{HwKbMouse, KEYBDINPUT, SendInput, co};

use super::person::Person;
use crate::keyboard::ENTER;
use crate::strokes::strike;

const TIME_UNTIL_THE_INPUT_METHOD_IS_READY: Duration = Duration::from_millis(800);
const TIME_BETWEEN_TWO_KEYS: Duration = Duration::from_millis(250);
const KEYS_OF_HAN: &str = "gks";
const KEYS_OF_HANGUL: &str = "gksrmf";

fn strike_the_key_for_hangul() {
    for flags in [co::KEYEVENTF::default(), co::KEYEVENTF::KEYUP] {
        let input = HwKbMouse::Kb(KEYBDINPUT {
            wVk: co::VK::HANGUL,
            wScan: 0,
            dwFlags: flags,
            time: 0,
            dwExtraInfo: 0,
        });
        assert_eq!(SendInput(&[input]).unwrap(), 1);
    }
}

fn types_in_hangul(person: &Person, keys: &str) {
    thread::sleep(TIME_UNTIL_THE_INPUT_METHOD_IS_READY);
    person.strikes(strike_the_key_for_hangul);
    thread::sleep(TIME_UNTIL_THE_INPUT_METHOD_IS_READY);
    for key in keys.chars() {
        person.types(&key.to_string());
        thread::sleep(TIME_BETWEEN_TWO_KEYS);
    }
}

#[test]
#[ignore = "the input language of the computer has to be Korean"]
fn finished_syllables_are_at_the_prompt() {
    let mut person = Person::at_the_keyboard("syllables");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    types_in_hangul(&person, KEYS_OF_HANGUL);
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
    types_in_hangul(&person, KEYS_OF_HAN);
    person.strikes(|| strike(ENTER));

    tab.until_it_has_the_line("한");
}
