use std::char::decode_utf16;
use std::collections::BTreeMap;
use std::iter;
use std::ops::RangeInclusive;

use hanji_configuration::pipe::told::{Key, KeyPhase, Letters, Modifier, Modifiers};

use crate::happening::MovedKey;
use crate::modifier_keys::{ModifierKeys, number_of_a_modifier};
use crate::said::Said;

const FIRST_HALVES_OF_A_LETTER: RangeInclusive<u16> = 0xD800..=0xDBFF;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Held {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LetterOfAKey {
    pub virtual_key: u16,
    pub letter: Option<char>,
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
    held: Held,
    times: u16,
}

#[derive(Clone, Copy, Debug)]
enum Pressed {
    WithWhatIsHeld,
    ForALetterOfAltGr,
}

#[derive(Debug, Default)]
pub struct Typing {
    waiting: Option<Waiting>,
    pressed: BTreeMap<u16, Pressed>,
    modifier_keys: ModifierKeys,
    first_half: Option<u16>,
}

impl Held {
    #[must_use]
    pub fn that_is_told_as(modifiers: Modifiers) -> Option<Self> {
        let either = [false, true];
        either
            .into_iter()
            .flat_map(|shift| either.map(|control| (shift, control)))
            .flat_map(|(shift, control)| {
                either.map(|alt| Self {
                    shift,
                    control,
                    alt,
                })
            })
            .find(|held| held.told() == modifiers)
    }

    #[must_use]
    pub fn told(self) -> Modifiers {
        let is_command = self.control && self.shift;
        let is_shift = if is_command { self.alt } else { self.shift };
        let bits = [
            (is_command, Modifier::Command),
            (is_shift, Modifier::Shift),
            (self.control && !is_command, Modifier::Control),
            (self.alt && !is_command, Modifier::Option),
        ];
        let held: Vec<Modifier> = bits
            .into_iter()
            .filter(|(is_held, _)| *is_held)
            .map(|(_, modifier)| modifier)
            .collect();
        Modifiers::of(&held)
    }

    #[must_use]
    pub fn holds_all_of(self, other: Self) -> bool {
        self.shift >= other.shift && self.control >= other.control && self.alt >= other.alt
    }

    fn is_alt_gr(self) -> bool {
        self.control && self.alt
    }

    fn lets_a_letter_be_typed(self) -> bool {
        self.control == self.alt
    }

    fn shift_alone(self) -> Self {
        Self {
            shift: self.shift,
            ..Self::default()
        }
    }
}

impl LetterOfAKey {
    fn visible(self) -> Option<char> {
        self.letter.filter(|letter| !letter.is_control())
    }

    #[must_use]
    pub fn told(self) -> Letters {
        Letters {
            given: String::new(),
            without_modifiers: self
                .visible()
                .map_or_default(|letter| letter.to_lowercase().collect()),
            with_shift: String::new(),
            with_command: latin_letter_of(self.virtual_key),
        }
    }
}

impl Struck {
    fn letter_of_the_key(&self) -> LetterOfAKey {
        LetterOfAKey {
            virtual_key: self.key.virtual_key,
            letter: self.letter,
        }
    }

    fn visible_letter(&self) -> Option<char> {
        self.letter_of_the_key().visible()
    }

    fn told(&self) -> Option<Key> {
        Some(Key {
            phase: self.key.phase,
            code: self.key.place.number()?,
            modifiers: self.held.told(),
            text: String::new(),
            letters: self.letter_of_the_key().told(),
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

fn with_its_letter(mut key: Key, held: Held, letter: char) -> Key {
    key.letters.given = letter.to_string();
    if letter.is_control() {
        return key;
    }
    if held.lets_a_letter_be_typed() {
        key.text = letter.to_string();
        key.modifiers = held.shift_alone().told();
    }
    if held.shift {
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
        if let Some(code) = number_of_a_modifier(struck.key) {
            let modifier = self.modifier_keys.strike(code, struck);
            said.extend(modifier.map(Said::ModifierKey));
            return said;
        }
        let Some(key) = struck.told() else {
            return said;
        };
        if key.phase == KeyPhase::Release {
            said.extend(self.release(key, struck.held).map(Said::Key));
            return said;
        }
        self.pressed.insert(key.code, Pressed::WithWhatIsHeld);
        let Struck { held, .. } = *struck;
        let times = struck.key.times;
        if struck.visible_letter().is_some() {
            self.waiting = Some(Waiting { key, held, times });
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
            Some(Waiting { key, held, times }) => {
                if held.is_alt_gr() && !letter.is_control() {
                    self.pressed.insert(key.code, Pressed::ForALetterOfAltGr);
                }
                said_each_time(with_its_letter(key, held, letter), times)
            }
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
            .map_or_default(|Waiting { key, times, .. }| said_each_time(key, times))
    }

    pub fn leave(&mut self, held: Held) -> Vec<Said> {
        let mut said = self.settle();
        said.extend(self.modifier_keys.let_go(held).map(Said::ModifierKey));
        said
    }

    fn release(&mut self, key: Key, held: Held) -> Option<Key> {
        match self.pressed.remove(&key.code)? {
            Pressed::WithWhatIsHeld => Some(key),
            Pressed::ForALetterOfAltGr => Some(Key {
                modifiers: held.shift_alone().told(),
                ..key
            }),
        }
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
