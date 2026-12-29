use std::char::decode_utf16;

use hanji_configuration::pipe::told::{Key, KeyPhase, Letters, Modifiers};

use crate::said::Said;

const NUMBER_OF_BACKSPACE: u16 = 0x33;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Part {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Typed {
    pub said: Vec<Said>,
    pub forgotten: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Composed {
    #[default]
    Nothing,
    NothingYet,
    Part(Part),
}

#[derive(Debug, Default)]
pub struct KeptText {
    units: Vec<u16>,
    sent: Vec<u16>,
    selection: Part,
    composed: Composed,
    told_composition: String,
}

impl Part {
    fn within(self, length: usize) -> Self {
        let start = self.start.min(length);
        Self {
            start,
            end: self.end.min(length).max(start),
        }
    }

    fn length(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    fn joined_with(self, other: Self) -> Self {
        Self {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

impl Composed {
    fn with(self, part: Part) -> Self {
        match self {
            Self::Nothing => Self::Nothing,
            Self::NothingYet => Self::Part(part),
            Self::Part(before) => Self::Part(before.joined_with(part)),
        }
    }
}

impl KeptText {
    pub fn begin_a_composition(&mut self) {
        self.composed = Composed::NothingYet;
    }

    pub fn complete_the_composition(&mut self) {
        self.composed = Composed::Nothing;
    }

    pub fn replace(&mut self, part: Part, units: Vec<u16>) {
        let part = part.within(self.units.len());
        let length = units.len();
        let grown = |end: usize| (end + length).saturating_sub(part.length());
        self.composed = match self.composed.with(part) {
            Composed::Part(composed) => Composed::Part(Part {
                end: grown(composed.end),
                ..composed
            }),
            Composed::Nothing | Composed::NothingYet => self.composed,
        };
        self.units.splice(part.start..part.end, units);
        let end = part.start + length;
        self.selection = Part { start: end, end };
    }

    pub fn select(&mut self, part: Part) {
        self.selection = part.within(self.units.len());
        if self.selection.length() > 0 {
            self.composed = self.composed.with(self.selection);
        }
    }

    #[must_use]
    pub fn selection(&self) -> Part {
        self.selection
    }

    #[must_use]
    pub fn units_in(&self, part: Part) -> Vec<u16> {
        let Part { start, end } = part.within(self.units.len());
        self.units.get(start..end).unwrap_or_default().to_vec()
    }

    pub fn take_what_was_typed(&mut self) -> Vec<Said> {
        match self.composed {
            Composed::Nothing => self.said_with_the_work_from(self.units.len()),
            Composed::NothingYet => Vec::new(),
            Composed::Part(composed) => self.said_with_the_work_from(composed.start),
        }
    }

    pub fn forget_what_is_finished(&mut self) -> Typed {
        match self.composed {
            Composed::Nothing => self.end_the_composition(),
            Composed::NothingYet | Composed::Part(_) => Typed::default(),
        }
    }

    pub fn end_the_composition(&mut self) -> Typed {
        let forgotten = self.units.len();
        let said = self.said_with_the_work_from(forgotten);
        *self = Self::default();
        Typed { said, forgotten }
    }

    fn said_with_the_work_from(&mut self, start: usize) -> Vec<Said> {
        let mut finished = self.units_in(Part {
            start: 0,
            end: start,
        });
        let still_there = length_of_the_same_start(&self.sent, &finished);
        let taken_back = self.sent.split_off(still_there);
        let finished = finished.split_off(still_there);
        let mut said: Vec<Said> = decode_utf16(taken_back)
            .flat_map(|_| strike_backspace())
            .collect();
        if !finished.is_empty() {
            said.push(Said::Text(String::from_utf16_lossy(&finished)));
        }
        let composition = String::from_utf16_lossy(&self.units_in(Part {
            start,
            end: self.units.len(),
        }));
        let begins_anew = !finished.is_empty() && !composition.is_empty();
        if begins_anew || composition != self.told_composition {
            self.told_composition.clone_from(&composition);
            said.push(Said::Composition(composition));
        }
        self.sent.extend(finished);
        said
    }
}

fn length_of_the_same_start(one: &[u16], other: &[u16]) -> usize {
    decode_utf16(one.iter().copied())
        .zip(decode_utf16(other.iter().copied()))
        .take_while(|(one, other)| one == other)
        .map(|(letter, _)| letter.map_or(1, char::len_utf16))
        .sum()
}

fn strike_backspace() -> [Said; 2] {
    [KeyPhase::Press, KeyPhase::Release].map(|phase| {
        Said::Key(Key {
            phase,
            code: NUMBER_OF_BACKSPACE,
            modifiers: Modifiers::default(),
            text: String::new(),
            letters: Letters {
                given: String::new(),
                without_modifiers: String::new(),
                with_shift: String::new(),
                with_command: String::new(),
            },
        })
    })
}
