use std::fmt::Write;

use hanji_configuration::pipe::told::{KeyPhase, Modifier};

use crate::keys::held::Held;
use crate::keys::table::{
    BACKSPACE, CARRIAGE_RETURN, FIRST_KITTY_NUMBER_OUTSIDE_THE_OLD_FORM,
    KITTY_NUMBER_OF_THE_ENTER_OF_THE_KEYPAD, Place, TAB, kitty_number_of_a_modifier,
    letter_of_the_us_layout,
};
use crate::keys::{CSI, Struck};

const TELLS_REPEATS_AND_RELEASES: u8 = 2;
const TELLS_OTHER_LETTERS: u8 = 4;
const TELLS_EVERY_KEY: u8 = 8;
const TELLS_THE_TEXT: u8 = 16;
const LETTER_OF_F3: char = 'R';
const NUMBER_OF_F3: u16 = 13;

#[derive(Clone, PartialEq, Eq, Debug)]
struct Sequence {
    code: String,
    held: Held,
    phase: KeyPhase,
    text: String,
    ends_with: char,
}

pub fn tells_a_text_in_a_sequence(flags: u8) -> bool {
    flags & TELLS_EVERY_KEY != 0 && flags & TELLS_THE_TEXT != 0
}

pub fn points_of(text: &str) -> String {
    let points: Vec<String> = text
        .chars()
        .map(|letter| u32::from(letter).to_string())
        .collect();
    points.join(":")
}

impl Sequence {
    fn bytes(&self) -> Vec<u8> {
        let phase = match self.phase {
            KeyPhase::Press => "",
            KeyPhase::Repeat => ":2",
            KeyPhase::Release => ":3",
        };
        let names_the_modifiers = !self.held.are_none() || !phase.is_empty();
        let modifiers = if names_the_modifiers {
            format!("{}{phase}", self.held.number())
        } else {
            String::new()
        };
        let is_of_a_letter = self.ends_with != 'u' && self.ends_with != '~';
        let code = if is_of_a_letter && !names_the_modifiers {
            ""
        } else {
            self.code.as_str()
        };
        let mut sequence = format!("{CSI}{code}");
        if names_the_modifiers || !self.text.is_empty() {
            sequence.push(';');
            sequence.push_str(&modifiers);
        }
        if !self.text.is_empty() {
            sequence.push(';');
            sequence.push_str(&self.text);
        }
        sequence.push(self.ends_with);
        sequence.into_bytes()
    }
}

fn phase_told(phase: KeyPhase, flags: u8) -> Option<KeyPhase> {
    if flags & TELLS_REPEATS_AND_RELEASES != 0 {
        return Some(phase);
    }
    match phase {
        KeyPhase::Press | KeyPhase::Repeat => Some(KeyPhase::Press),
        KeyPhase::Release => None,
    }
}

fn code_and_end(struck: &Struck, flags: u8) -> Option<(String, char)> {
    let told = match struck.place {
        Some(Place::Letter(LETTER_OF_F3)) => (NUMBER_OF_F3.to_string(), '~'),
        Some(Place::Letter(letter)) => ("1".to_owned(), letter),
        Some(Place::Number { kitty, .. }) if kitty < FIRST_KITTY_NUMBER_OUTSIDE_THE_OLD_FORM => {
            (kitty.to_string(), '~')
        }
        Some(Place::Number { kitty, .. } | Place::Keypad { kitty, .. }) => (kitty.to_string(), 'u'),
        Some(Place::ControlByte { byte }) => (byte.to_string(), 'u'),
        Some(Place::KeypadEnter) => (KITTY_NUMBER_OF_THE_ENTER_OF_THE_KEYPAD.to_string(), 'u'),
        None => (code_of_a_letter(struck, flags)?, 'u'),
    };
    Some(told)
}

fn code_of_a_letter(struck: &Struck, flags: u8) -> Option<String> {
    let letter = struck.letter?;
    let mut code = u32::from(letter).to_string();
    if flags & TELLS_OTHER_LETTERS == 0 {
        return Some(code);
    }
    let shifted = struck
        .shifted
        .filter(|shifted| struck.held.hold(Modifier::Shift) && *shifted != letter);
    let of_the_us_layout = letter_of_the_us_layout(struck.code).filter(|other| *other != letter);
    let written = match (shifted, of_the_us_layout) {
        (None, None) => Ok(()),
        (Some(shifted), None) => write!(code, ":{}", u32::from(shifted)),
        (None, Some(other)) => write!(code, "::{}", u32::from(other)),
        (Some(shifted), Some(other)) => {
            write!(code, ":{}:{}", u32::from(shifted), u32::from(other))
        }
    };
    written.is_ok().then_some(code)
}

fn bytes_without_a_sequence(struck: &Struck) -> Option<Vec<u8>> {
    let is_pressed = struck.phase != KeyPhase::Release;
    let held = struck.held.without(Modifier::CapsLock);
    match struck.place {
        Some(Place::ControlByte {
            byte: byte @ (CARRIAGE_RETURN | TAB | BACKSPACE),
        }) => {
            if !is_pressed {
                Some(Vec::new())
            } else if held.are_none() {
                Some(vec![byte])
            } else {
                None
            }
        }
        Some(Place::Keypad { .. }) | None if is_pressed && !struck.text.is_empty() => {
            Some(struck.text.clone().into_bytes())
        }
        Some(
            Place::ControlByte { .. }
            | Place::Keypad { .. }
            | Place::KeypadEnter
            | Place::Letter(_)
            | Place::Number { .. },
        )
        | None => None,
    }
}

pub fn bytes_of(struck: &Struck, flags: u8) -> Vec<u8> {
    let Some(phase) = phase_told(struck.phase, flags) else {
        return Vec::new();
    };
    if flags & TELLS_EVERY_KEY == 0
        && let Some(bytes) = bytes_without_a_sequence(struck)
    {
        return bytes;
    }
    let Some((code, ends_with)) = code_and_end(struck, flags) else {
        return if phase == KeyPhase::Release {
            Vec::new()
        } else {
            struck.text.clone().into_bytes()
        };
    };
    let has_a_text = matches!(struck.place, None | Some(Place::Keypad { .. }));
    let tells_its_text =
        tells_a_text_in_a_sequence(flags) && has_a_text && phase != KeyPhase::Release;
    let text = if tells_its_text {
        points_of(&struck.text)
    } else {
        String::new()
    };
    Sequence {
        code,
        held: struck.held,
        phase,
        text,
        ends_with,
    }
    .bytes()
}

pub fn bytes_of_a_modifier((code, phase): (u16, KeyPhase), held: Held, flags: u8) -> Vec<u8> {
    let number = kitty_number_of_a_modifier(code).filter(|_| flags & TELLS_EVERY_KEY != 0);
    let (Some(number), Some(phase)) = (number, phase_told(phase, flags)) else {
        return Vec::new();
    };
    Sequence {
        code: number.to_string(),
        held,
        phase,
        text: String::new(),
        ends_with: 'u',
    }
    .bytes()
}
