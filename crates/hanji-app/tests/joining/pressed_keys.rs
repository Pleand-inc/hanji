#![cfg(test)]

use hanji_configuration::pipe::told::{
    Key, KeyPhase, Letters, Modifier, ModifierKey, Modifiers, Told,
};

use crate::world::World;

pub const ENTER: u16 = 0x24;
pub const TAB: u16 = 0x30;
pub const BACKSPACE: u16 = 0x33;
pub const ESCAPE: u16 = 0x35;
pub const FIVE_OF_THE_KEYPAD: u16 = 0x57;
pub const LEFT: u16 = 0x7B;
pub const RIGHT: u16 = 0x7C;
pub const DOWN: u16 = 0x7D;
pub const UP: u16 = 0x7E;
pub const LEFT_SHIFT: u16 = 56;

pub fn letter_key(code: u16, (letter, latin): (&str, &str)) -> Key {
    Key {
        phase: KeyPhase::Press,
        code,
        modifiers: Modifiers::default(),
        text: letter.to_owned(),
        letters: Letters {
            given: letter.to_owned(),
            without_modifiers: letter.to_owned(),
            with_shift: latin.to_uppercase(),
            with_command: latin.to_owned(),
        },
    }
}

pub fn letter(text: &str) -> Key {
    let codes = [
        ("a", 0),
        ("b", 11),
        ("c", 8),
        ("d", 2),
        ("e", 14),
        ("f", 3),
        ("g", 5),
        ("i", 34),
        ("j", 38),
        ("k", 40),
        ("l", 37),
        ("m", 46),
        ("n", 45),
        ("o", 31),
        ("p", 35),
        ("q", 12),
        ("r", 15),
        ("s", 1),
        ("t", 17),
        ("u", 32),
        ("v", 9),
        ("w", 13),
        ("x", 7),
        ("y", 16),
        ("z", 6),
        ("1", 18),
        ("2", 19),
        ("3", 20),
        ("7", 26),
        ("8", 28),
        ("9", 25),
        ("0", 29),
        (",", 43),
        ("-", 27),
        ("=", 24),
        (" ", 49),
    ];
    let code = codes.iter().find(|(held, _)| *held == text).unwrap().1;
    letter_key(code, (text, text))
}

pub fn named(code: u16) -> Key {
    let sign = match code {
        ENTER => "\r",
        TAB => "\t",
        BACKSPACE => "\u{7F}",
        ESCAPE => "\u{1B}",
        FIVE_OF_THE_KEYPAD => "5",
        UP => "\u{F700}",
        LEFT => "\u{F702}",
        RIGHT => "\u{F703}",
        DOWN => "\u{F701}",
        _ => "",
    };
    letter_key(code, (sign, sign))
}

pub fn with(key: Key, held: &[Modifier]) -> Key {
    let gives_a_text = held.iter().all(|modifier| *modifier == Modifier::Shift);
    Key {
        modifiers: Modifiers::of(held),
        text: if gives_a_text {
            key.text
        } else {
            String::new()
        },
        ..key
    }
}

pub fn command(text: &str) -> Key {
    with(letter(text), &[Modifier::Command])
}

pub fn command_and_shift(text: &str) -> Key {
    with(letter(text), &[Modifier::Command, Modifier::Shift])
}

pub fn control(text: &str) -> Key {
    with(letter(text), &[Modifier::Control])
}

pub fn repeated(key: Key) -> Key {
    Key {
        phase: KeyPhase::Repeat,
        ..key
    }
}

pub fn released(key: Key) -> Key {
    Key {
        phase: KeyPhase::Release,
        ..key
    }
}

impl World {
    pub fn press(&mut self, key: Key) {
        self.tell(Told::Key(key));
    }

    pub fn press_and_let_go(&mut self, key: Key) {
        self.press(key.clone());
        self.press(released(key));
    }

    pub fn type_text(&mut self, letters: &str) {
        for one in letters.chars() {
            self.press_and_let_go(letter(&one.to_string()));
        }
    }

    pub fn compose(&mut self, text: &str) {
        self.tell(Told::Composition(text.to_owned()));
    }

    pub fn confirm(&mut self, text: &str) {
        self.tell_at_once(vec![
            Told::Text(text.to_owned()),
            Told::Composition(String::new()),
        ]);
    }

    pub fn hold(&mut self, held: &[Modifier]) {
        let code = if held.contains(&Modifier::Command) {
            55
        } else {
            LEFT_SHIFT
        };
        self.tell(Told::ModifierKey(ModifierKey {
            code,
            modifiers_after_it: Modifiers::of(held),
        }));
    }
}
