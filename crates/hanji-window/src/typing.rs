use std::char::decode_utf16;
use std::collections::BTreeSet;
use std::iter;
use std::ops::RangeInclusive;

use hanji_configuration::pipe::told::{Key, KeyPhase, Letters, Modifier, Modifiers};

use crate::happening::MovedKey;
use crate::said::Said;

const FIRST_HALVES_OF_A_LETTER: RangeInclusive<u16> = 0xD800..=0xDBFF;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Held {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Struck {
    pub key: MovedKey,
    pub letter: Option<char>,
    pub held: Held,
}

#[derive(Debug)]
struct Waiting {
    key: Key,
    times: u16,
}

#[derive(Debug, Default)]
pub struct Typing {
    waiting: Option<Waiting>,
    pressed: BTreeSet<u16>,
    first_half: Option<u16>,
}

impl Held {
    fn told(self) -> Modifiers {
        let bits = [
            (self.shift, Modifier::Shift),
            (self.control, Modifier::Control),
            (self.alt, Modifier::Option),
        ];
        let held: Vec<Modifier> = bits
            .into_iter()
            .filter(|(is_held, _)| *is_held)
            .map(|(_, modifier)| modifier)
            .collect();
        Modifiers::of(&held)
    }
}

impl Struck {
    fn visible_letter(&self) -> Option<char> {
        self.letter.filter(|letter| !letter.is_control())
    }

    fn told(&self) -> Option<Key> {
        Some(Key {
            phase: self.key.phase,
            code: self.key.place.number()?,
            modifiers: self.held.told(),
            text: String::new(),
            letters: Letters {
                given: String::new(),
                without_modifiers: self
                    .visible_letter()
                    .map_or_default(|letter| letter.to_lowercase().collect()),
                with_shift: String::new(),
                with_command: latin_letter_of(self.key.virtual_key),
            },
        })
    }
}

fn latin_letter_of(virtual_key: u16) -> String {
    u8::try_from(virtual_key)
        .ok()
        .map(char::from)
        .filter(|letter| letter.is_ascii_uppercase() || letter.is_ascii_digit())
        .map_or_default(|letter| letter.to_ascii_lowercase().to_string())
}

fn with_its_letter(mut key: Key, letter: char) -> Key {
    let is_with_control = key.modifiers.hold(Modifier::Control);
    let is_with_alt = key.modifiers.hold(Modifier::Option);
    let is_with_shift = key.modifiers.hold(Modifier::Shift);
    key.letters.given = letter.to_string();
    if letter.is_control() {
        return key;
    }
    if is_with_control == is_with_alt {
        key.text = letter.to_string();
        key.modifiers = Held {
            shift: is_with_shift,
            ..Held::default()
        }
        .told();
    }
    if is_with_shift {
        key.letters.with_shift = letter.to_string();
    }
    key
}

fn said_each_time(key: Key, times: u16) -> Vec<Said> {
    let again = Key {
        phase: KeyPhase::Repeat,
        ..key.clone()
    };
    let times_again = usize::from(times).saturating_sub(1);
    iter::once(key)
        .chain(iter::repeat_n(again, times_again))
        .map(Said::Key)
        .collect()
}

impl Typing {
    #[must_use]
    pub fn waits_for_a_letter(&self) -> bool {
        self.waiting.is_some()
    }

    pub fn strike(&mut self, struck: &Struck) -> Vec<Said> {
        let mut said = self.settle();
        let Some(key) = struck.told() else {
            return said;
        };
        if key.phase == KeyPhase::Release {
            if self.pressed.remove(&key.code) {
                said.push(Said::Key(key));
            }
            return said;
        }
        self.pressed.insert(key.code);
        let times = struck.key.times;
        if struck.visible_letter().is_some() {
            self.waiting = Some(Waiting { key, times });
        } else {
            said.extend(said_each_time(key, times));
        }
        said
    }

    pub fn take_a_character(&mut self, unit: u16) -> Vec<Said> {
        let Some(letter) = self.letter_that_ends_with(unit) else {
            return Vec::new();
        };
        match self.waiting.take() {
            Some(Waiting { key, times }) => said_each_time(with_its_letter(key, letter), times),
            None if letter.is_control() => Vec::new(),
            None => vec![Said::Text(letter.to_string())],
        }
    }

    pub fn drop_the_dead_key(&mut self) {
        if let Some(Waiting { key, .. }) = self.waiting.take() {
            self.pressed.remove(&key.code);
        }
    }

    pub fn settle(&mut self) -> Vec<Said> {
        self.waiting
            .take()
            .map_or_default(|Waiting { key, times }| said_each_time(key, times))
    }

    fn letter_that_ends_with(&mut self, unit: u16) -> Option<char> {
        let units = self.first_half.take().into_iter().chain([unit]);
        let letter = decode_utf16(units).last().and_then(Result::ok);
        if FIRST_HALVES_OF_A_LETTER.contains(&unit) {
            self.first_half = Some(unit);
        }
        letter
    }
}
