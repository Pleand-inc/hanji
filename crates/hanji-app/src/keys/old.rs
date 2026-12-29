use hanji_configuration::pipe::told::Modifier;
use hanji_protocol::screen::{Mode, Modes};

use crate::keys::table::{BACKSPACE, CARRIAGE_RETURN, ESCAPE, Place, TAB};
use crate::keys::{CSI, SS3, Struck, bytes_of_a_cursor_key};

const BACKSPACE_WITH_CONTROL: u8 = 0x08;
const BITS_OF_A_CONTROL_BYTE: u8 = 0x1F;
const SIGNS_WITH_A_CONTROL_BYTE: [(char, u8); 11] = [
    (' ', 0x00),
    ('2', 0x00),
    ('3', 0x1B),
    ('4', 0x1C),
    ('5', 0x1D),
    ('6', 0x1E),
    ('7', 0x1F),
    ('/', 0x1F),
    ('-', 0x1F),
    ('8', 0x7F),
    ('?', 0x7F),
];

fn control_byte_of(letter: char) -> Option<u8> {
    let byte = u8::try_from(letter).ok()?;
    if byte.is_ascii_alphabetic() || (b'@'..=b'_').contains(&byte) {
        return Some(byte & BITS_OF_A_CONTROL_BYTE);
    }
    let mut signs = SIGNS_WITH_A_CONTROL_BYTE.iter();
    signs
        .find(|(sign, _)| *sign == letter)
        .map(|(_, byte)| *byte)
}

fn code_told_with_its_modifier(struck: &Struck) -> Option<u32> {
    let is_with_shift_alone = struck
        .held
        .without(Modifier::Shift)
        .without(Modifier::CapsLock)
        .are_none();
    match struck.place {
        Some(Place::ControlByte { byte }) => {
            let is_a_tab_with_shift_alone = byte == TAB && is_with_shift_alone;
            (!is_a_tab_with_shift_alone).then_some(u32::from(byte))
        }
        Some(Place::KeypadEnter) => Some(u32::from(CARRIAGE_RETURN)),
        Some(Place::Letter(_) | Place::Number { .. }) => None,
        Some(Place::Keypad { .. }) | None => struck
            .typed_letter()
            .filter(|_| !is_with_shift_alone)
            .map(u32::from),
    }
}

pub fn told_with_its_modifier(struck: &Struck) -> Option<Vec<u8>> {
    let held = struck.held.without(Modifier::CapsLock);
    if held.are_none() {
        return None;
    }
    let code = code_told_with_its_modifier(struck)?;
    Some(format!("{CSI}27;{};{code}~", held.number()).into_bytes())
}

fn is_a_key_with_an_ss3_form(letter: char) -> bool {
    ('P'..='S').contains(&letter)
}

fn bytes_of_a_place(struck: &Struck, (place, modes): (Place, Modes)) -> Option<Vec<u8>> {
    let held = struck.held.without(Modifier::CapsLock);
    let number = held.number();
    let bytes = match place {
        Place::Letter(letter) if !held.are_none() => {
            format!("{CSI}1;{number}{letter}").into_bytes()
        }
        Place::Letter(letter) if is_a_key_with_an_ss3_form(letter) => {
            format!("{SS3}{letter}").into_bytes()
        }
        Place::Letter(letter) => bytes_of_a_cursor_key(letter, modes),
        Place::Number { old, .. } if held.are_none() => format!("{CSI}{old}~").into_bytes(),
        Place::Number { old, .. } => format!("{CSI}{old};{number}~").into_bytes(),
        Place::ControlByte { byte: TAB } if held.hold(Modifier::Shift) => {
            format!("{CSI}Z").into_bytes()
        }
        Place::ControlByte { byte: BACKSPACE } if held.hold(Modifier::Control) => {
            vec![BACKSPACE_WITH_CONTROL]
        }
        Place::ControlByte { byte } => vec![byte],
        Place::Keypad { .. } | Place::KeypadEnter => {
            let is_in_the_application_form =
                held.are_none() && modes.set.hold(Mode::KeypadInTheApplicationForm);
            let letter = place
                .letter_in_the_application_form()
                .filter(|_| is_in_the_application_form);
            match (letter, place.sign()) {
                (Some(letter), _) => format!("{SS3}{letter}").into_bytes(),
                (None, None) => vec![CARRIAGE_RETURN],
                (None, Some(_)) => return None,
            }
        }
    };
    let names_its_modifiers = matches!(place, Place::Letter(_) | Place::Number { .. });
    if held.hold(Modifier::Option) && !names_its_modifiers {
        return Some([&[ESCAPE], bytes.as_slice()].concat());
    }
    Some(bytes)
}

pub fn bytes_of(struck: &Struck, modes: Modes) -> Vec<u8> {
    let of_its_place = struck
        .place
        .and_then(|place| bytes_of_a_place(struck, (place, modes)));
    if let Some(bytes) = of_its_place {
        return bytes;
    }
    if !struck.text.is_empty() {
        return struck.text.clone().into_bytes();
    }
    let Some(letter) = struck.typed_letter() else {
        return Vec::new();
    };
    let control_byte = struck
        .letter
        .filter(|_| struck.held.hold(Modifier::Control))
        .and_then(|plain| control_byte_of(plain).or_else(|| control_byte_of(letter)));
    let own = control_byte.map_or_else(|| letter.to_string().into_bytes(), |byte| vec![byte]);
    if struck.held.hold(Modifier::Option) {
        [&[ESCAPE], own.as_slice()].concat()
    } else {
        own
    }
}
