mod held;
mod kitty;
mod old;
pub mod table;

use std::ops::RangeInclusive;

use hanji_configuration::pipe::told::{Key, KeyPhase, Modifier, ModifierKey};
use hanji_protocol::screen::{Mode, Modes};

use crate::contents::modes_that_no_program_set;
use crate::keys::held::Held;
use crate::keys::table::{CODE_OF_ESCAPE, Place, place_of};

pub const CSI: &str = "\u{1B}[";
pub const SS3: &str = "\u{1B}O";

const LETTER_THAT_STOPS_WITH_CONTROL: char = 'c';
const LEVEL_THAT_TELLS_OTHER_KEYS: u8 = 2;
const SIGNS_OF_KEYS_WITHOUT_A_TEXT: RangeInclusive<char> = '\u{F700}'..='\u{F8FF}';

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Forms {
    pub modes: Modes,
    pub option_is_alt: bool,
}

impl Default for Forms {
    fn default() -> Self {
        Self {
            modes: modes_that_no_program_set(),
            option_is_alt: true,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Struck {
    code: u16,
    phase: KeyPhase,
    held: Held,
    place: Option<Place>,
    letter: Option<char>,
    shifted: Option<char>,
    text: String,
}

fn first_of(text: &str) -> Option<char> {
    text.chars().next()
}

fn letter_of(key: &Key) -> Option<char> {
    let plain = first_of(&key.letters.without_modifiers);
    plain
        .filter(char::is_ascii)
        .or_else(|| first_of(&key.letters.with_command))
        .or(plain)
        .map(|letter| letter.to_ascii_lowercase())
        .filter(|letter| is_typed(*letter))
}

fn is_typed(letter: char) -> bool {
    !letter.is_control() && !SIGNS_OF_KEYS_WITHOUT_A_TEXT.contains(&letter)
}

#[must_use]
pub fn begins_a_line(key: &Key, forms: Forms) -> bool {
    let struck = Struck::of(key, forms);
    let stops = struck.held.hold(Modifier::Control)
        && struck.letter == Some(LETTER_THAT_STOPS_WITH_CONTROL);
    key.code != CODE_OF_ESCAPE && !stops && !bytes_of(key, forms).is_empty()
}

fn shifted_letter_of(key: &Key) -> Option<char> {
    let letter = letter_of(key)?;
    if letter.is_ascii_alphabetic() {
        return Some(letter.to_ascii_uppercase());
    }
    first_of(&key.letters.with_shift)
        .filter(|shifted| shifted.is_ascii() && !shifted.is_control())
        .or(Some(letter))
}

impl Struck {
    fn of(key: &Key, forms: Forms) -> Self {
        let place = place_of(key.code);
        let held = Held::of(key.modifiers);
        let is_with_alt = held.hold(Modifier::Option)
            && (forms.option_is_alt || key.text.is_empty() || place.is_some());
        let has_a_text = !held.hold(Modifier::Control) && !is_with_alt;
        let held = if is_with_alt {
            held
        } else {
            held.without(Modifier::Option)
        };
        let letter = place.and_then(Place::sign).or_else(|| letter_of(key));
        let shifted = place
            .and_then(Place::sign)
            .or_else(|| shifted_letter_of(key));
        let own = if held.hold(Modifier::Shift) {
            shifted
        } else {
            letter
        };
        let text = if !has_a_text {
            String::new()
        } else if key.text.is_empty() || key.text.chars().any(|letter| !is_typed(letter)) {
            own.map_or_default(String::from)
        } else {
            key.text.clone()
        };
        Self {
            code: key.code,
            phase: key.phase,
            held,
            place,
            letter,
            shifted,
            text,
        }
    }

    fn typed_letter(&self) -> Option<char> {
        if self.held.hold(Modifier::Shift) {
            self.shifted
        } else {
            self.letter
        }
    }
}

#[must_use]
pub fn bytes_of(key: &Key, forms: Forms) -> Vec<u8> {
    let struck = Struck::of(key, forms);
    if forms.modes.keyboard_flags != 0 {
        return kitty::bytes_of(&struck, forms.modes.keyboard_flags);
    }
    if struck.phase == KeyPhase::Release {
        return Vec::new();
    }
    if forms.modes.level_of_modify_other_keys == LEVEL_THAT_TELLS_OTHER_KEYS
        && let Some(told) = old::told_with_its_modifier(&struck)
    {
        return told;
    }
    old::bytes_of(&struck, forms.modes)
}

#[must_use]
pub fn bytes_of_a_modifier((key, phase): (ModifierKey, KeyPhase), modes: Modes) -> Vec<u8> {
    let held = Held::of(key.modifiers_after_it);
    kitty::bytes_of_a_modifier((key.code, phase), held, modes.keyboard_flags)
}

#[must_use]
pub fn bytes_of_a_text(text: &str, modes: Modes) -> Vec<u8> {
    let text: String = text.chars().filter(|letter| !letter.is_control()).collect();
    if text.is_empty() {
        return Vec::new();
    }
    if kitty::tells_a_text_in_a_sequence(modes.keyboard_flags) {
        let points = kitty::points_of(&text);
        return format!("{CSI}0;;{points}u").into_bytes();
    }
    text.into_bytes()
}

#[must_use]
pub fn bytes_of_a_cursor_key(letter: char, modes: Modes) -> Vec<u8> {
    let beginning = if modes.set.hold(Mode::CursorKeysInTheApplicationForm) {
        SS3
    } else {
        CSI
    };
    format!("{beginning}{letter}").into_bytes()
}
