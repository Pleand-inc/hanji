#![cfg(test)]

use hanji_configuration::pipe::told::{Key, KeyPhase, Letters, Modifier, Modifiers};
use hanji_protocol::screen::{Mode, Modes, MouseReports, SetModes};
use libghostty_vt::key;

const MODIFIERS: [Modifier; 5] = [
    Modifier::Shift,
    Modifier::Option,
    Modifier::Control,
    Modifier::Command,
    Modifier::CapsLock,
];
pub const PHASES: [KeyPhase; 3] = [KeyPhase::Press, KeyPhase::Repeat, KeyPhase::Release];

const LEVELS_OF_MODIFY_OTHER_KEYS: [u8; 3] = [0, 1, 2];
const EVERY_KEYBOARD_FLAG: u8 = 31;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KeyOfBoth {
    pub code: u16,
    pub of_the_reference: key::Key,
    pub signs: Option<(char, char)>,
}

const fn named(code: u16, of_the_reference: key::Key) -> KeyOfBoth {
    KeyOfBoth {
        code,
        of_the_reference,
        signs: None,
    }
}

const fn typing(code: u16, of_the_reference: key::Key, signs: (char, char)) -> KeyOfBoth {
    KeyOfBoth {
        code,
        of_the_reference,
        signs: Some(signs),
    }
}

pub const KEYS: [KeyOfBoth; 98] = [
    named(0x7E, key::Key::ArrowUp),
    named(0x7D, key::Key::ArrowDown),
    named(0x7C, key::Key::ArrowRight),
    named(0x7B, key::Key::ArrowLeft),
    named(0x73, key::Key::Home),
    named(0x77, key::Key::End),
    named(0x7A, key::Key::F1),
    named(0x78, key::Key::F2),
    named(0x63, key::Key::F3),
    named(0x76, key::Key::F4),
    named(0x72, key::Key::Insert),
    named(0x75, key::Key::Delete),
    named(0x74, key::Key::PageUp),
    named(0x79, key::Key::PageDown),
    named(0x60, key::Key::F5),
    named(0x61, key::Key::F6),
    named(0x62, key::Key::F7),
    named(0x64, key::Key::F8),
    named(0x65, key::Key::F9),
    named(0x6D, key::Key::F10),
    named(0x67, key::Key::F11),
    named(0x6F, key::Key::F12),
    named(0x69, key::Key::F13),
    named(0x6B, key::Key::F14),
    named(0x71, key::Key::F15),
    named(0x6A, key::Key::F16),
    named(0x40, key::Key::F17),
    named(0x4F, key::Key::F18),
    named(0x50, key::Key::F19),
    named(0x5A, key::Key::F20),
    named(0x24, key::Key::Enter),
    named(0x30, key::Key::Tab),
    named(0x33, key::Key::Backspace),
    named(0x35, key::Key::Escape),
    named(0x4C, key::Key::NumpadEnter),
    typing(0x52, key::Key::Numpad0, ('0', '0')),
    typing(0x53, key::Key::Numpad1, ('1', '1')),
    typing(0x54, key::Key::Numpad2, ('2', '2')),
    typing(0x55, key::Key::Numpad3, ('3', '3')),
    typing(0x56, key::Key::Numpad4, ('4', '4')),
    typing(0x57, key::Key::Numpad5, ('5', '5')),
    typing(0x58, key::Key::Numpad6, ('6', '6')),
    typing(0x59, key::Key::Numpad7, ('7', '7')),
    typing(0x5B, key::Key::Numpad8, ('8', '8')),
    typing(0x5C, key::Key::Numpad9, ('9', '9')),
    typing(0x41, key::Key::NumpadDecimal, ('.', '.')),
    typing(0x4B, key::Key::NumpadDivide, ('/', '/')),
    typing(0x43, key::Key::NumpadMultiply, ('*', '*')),
    typing(0x4E, key::Key::NumpadSubtract, ('-', '-')),
    typing(0x45, key::Key::NumpadAdd, ('+', '+')),
    typing(0, key::Key::A, ('a', 'A')),
    typing(1, key::Key::S, ('s', 'S')),
    typing(2, key::Key::D, ('d', 'D')),
    typing(3, key::Key::F, ('f', 'F')),
    typing(4, key::Key::H, ('h', 'H')),
    typing(5, key::Key::G, ('g', 'G')),
    typing(6, key::Key::Z, ('z', 'Z')),
    typing(7, key::Key::X, ('x', 'X')),
    typing(8, key::Key::C, ('c', 'C')),
    typing(9, key::Key::V, ('v', 'V')),
    typing(11, key::Key::B, ('b', 'B')),
    typing(12, key::Key::Q, ('q', 'Q')),
    typing(13, key::Key::W, ('w', 'W')),
    typing(14, key::Key::E, ('e', 'E')),
    typing(15, key::Key::R, ('r', 'R')),
    typing(16, key::Key::Y, ('y', 'Y')),
    typing(17, key::Key::T, ('t', 'T')),
    typing(18, key::Key::Digit1, ('1', '!')),
    typing(19, key::Key::Digit2, ('2', '@')),
    typing(20, key::Key::Digit3, ('3', '#')),
    typing(21, key::Key::Digit4, ('4', '$')),
    typing(22, key::Key::Digit6, ('6', '^')),
    typing(23, key::Key::Digit5, ('5', '%')),
    typing(24, key::Key::Equal, ('=', '+')),
    typing(25, key::Key::Digit9, ('9', '(')),
    typing(26, key::Key::Digit7, ('7', '&')),
    typing(27, key::Key::Minus, ('-', '_')),
    typing(28, key::Key::Digit8, ('8', '*')),
    typing(29, key::Key::Digit0, ('0', ')')),
    typing(30, key::Key::BracketRight, (']', '}')),
    typing(31, key::Key::O, ('o', 'O')),
    typing(32, key::Key::U, ('u', 'U')),
    typing(33, key::Key::BracketLeft, ('[', '{')),
    typing(34, key::Key::I, ('i', 'I')),
    typing(35, key::Key::P, ('p', 'P')),
    typing(37, key::Key::L, ('l', 'L')),
    typing(38, key::Key::J, ('j', 'J')),
    typing(39, key::Key::Quote, ('\'', '"')),
    typing(40, key::Key::K, ('k', 'K')),
    typing(41, key::Key::Semicolon, (';', ':')),
    typing(42, key::Key::Backslash, ('\\', '|')),
    typing(43, key::Key::Comma, (',', '<')),
    typing(44, key::Key::Slash, ('/', '?')),
    typing(45, key::Key::N, ('n', 'N')),
    typing(46, key::Key::M, ('m', 'M')),
    typing(47, key::Key::Period, ('.', '>')),
    typing(49, key::Key::Space, (' ', ' ')),
    typing(50, key::Key::Backquote, ('`', '~')),
];

pub const KEYS_OF_THE_MODIFIERS: [KeyOfBoth; 7] = [
    named(56, key::Key::ShiftLeft),
    named(59, key::Key::ControlLeft),
    named(58, key::Key::AltLeft),
    named(60, key::Key::ShiftRight),
    named(62, key::Key::ControlRight),
    named(61, key::Key::AltRight),
    named(57, key::Key::CapsLock),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stroke {
    pub key: KeyOfBoth,
    pub phase: KeyPhase,
    pub held: Modifiers,
}

impl Stroke {
    fn typed(self) -> Option<char> {
        let (plain, shifted) = self.key.signs?;
        let is_a_capital = plain.is_ascii_alphabetic() && self.held.hold(Modifier::CapsLock);
        Some(if self.held.hold(Modifier::Shift) || is_a_capital {
            shifted
        } else {
            plain
        })
    }

    pub fn of_the_app(self) -> Key {
        let text_of = |sign: Option<char>| sign.map_or_else(String::new, String::from);
        let gives_no_text = [Modifier::Option, Modifier::Control, Modifier::Command]
            .into_iter()
            .any(|modifier| self.held.hold(modifier));
        let typed = text_of(self.typed());
        let plain = text_of(self.key.signs.map(|(plain, _)| plain));
        Key {
            phase: self.phase,
            code: self.key.code,
            modifiers: self.held,
            text: if gives_no_text {
                String::new()
            } else {
                typed.clone()
            },
            letters: Letters {
                given: typed,
                without_modifiers: plain.clone(),
                with_shift: text_of(self.key.signs.map(|(_, shifted)| shifted)),
                with_command: plain,
            },
        }
    }

    pub fn of_the_reference(self) -> key::Event<'static> {
        let mut event = key::Event::new().unwrap();
        event
            .set_action(match self.phase {
                KeyPhase::Press => key::Action::Press,
                KeyPhase::Repeat => key::Action::Repeat,
                KeyPhase::Release => key::Action::Release,
            })
            .set_key(self.key.of_the_reference)
            .set_mods(modifiers_of_the_reference(self.held));
        if let Some((plain, _)) = self.key.signs {
            let taken_by_the_text = modifiers_of_the_reference(self.held) & key::Mods::SHIFT;
            event
                .set_consumed_mods(taken_by_the_text)
                .set_utf8(self.typed())
                .set_unshifted_codepoint(plain);
        }
        event
    }
}

pub fn modifiers_of_the_reference(held: Modifiers) -> key::Mods {
    [
        (Modifier::Shift, key::Mods::SHIFT),
        (Modifier::Option, key::Mods::ALT),
        (Modifier::Control, key::Mods::CTRL),
        (Modifier::Command, key::Mods::SUPER),
        (Modifier::CapsLock, key::Mods::CAPS_LOCK),
    ]
    .into_iter()
    .filter(|(modifier, _)| held.hold(*modifier))
    .fold(key::Mods::empty(), |all, (_, one)| all | one)
}

pub fn every_set_of_modifiers() -> Vec<Modifiers> {
    (0..1_u8 << MODIFIERS.len())
        .map(|set| {
            let held = MODIFIERS
                .iter()
                .enumerate()
                .filter(|(place, _)| set & (1 << place) != 0)
                .map(|(_, modifier)| *modifier)
                .collect::<Vec<_>>();
            Modifiers::of(&held)
        })
        .collect()
}

fn modes_with(set: &[Mode], (level, flags): (u8, u8)) -> Modes {
    Modes {
        set: set
            .iter()
            .fold(SetModes::default(), |all, mode| all.with(*mode)),
        mouse: MouseReports::None,
        level_of_modify_other_keys: level,
        keyboard_flags: flags,
    }
}

pub fn every_value_of_the_modes_of_a_key() -> Vec<Modes> {
    let cursor_keys = Mode::CursorKeysInTheApplicationForm;
    let keypad = Mode::KeypadInTheApplicationForm;
    let sets: [&[Mode]; 4] = [&[], &[cursor_keys], &[keypad], &[cursor_keys, keypad]];
    let mut every_value = Vec::new();
    for set in sets {
        for level in LEVELS_OF_MODIFY_OTHER_KEYS {
            for flags in 0..=EVERY_KEYBOARD_FLAG {
                every_value.push(modes_with(set, (level, flags)));
            }
        }
    }
    every_value
}
