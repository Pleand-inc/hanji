use std::mem;

use hanji_engine::reader::{Event, Reader, Sequence};
use hanji_engine_rules::{Class, State, class_of, next_state};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Act {
    Character(char),
    Control(u8),
    Escape(Sequence, u8),
    ControlSequence(Sequence, u8),
    Osc(Vec<u8>),
    Dcs(Vec<u8>),
    IgnoredString,
    StringCutOff,
    SequenceCutOffByAByte,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Step {
    pub offset: usize,
    pub bytes: Vec<u8>,
    pub acts: Vec<Act>,
    pub ends_in_text: bool,
}

impl Step {
    #[must_use]
    pub fn sequence_alone(&self) -> Option<(&Sequence, u8)> {
        let [Act::ControlSequence(sequence, last)] = self.acts.as_slice() else {
            return None;
        };
        Some((sequence, *last))
    }

    #[must_use]
    pub fn last_character(&self) -> Option<char> {
        let Some(Act::Character(character)) = self.acts.last() else {
            return None;
        };
        Some(*character)
    }

    #[must_use]
    pub fn last_osc(&self) -> Option<&[u8]> {
        let Some(Act::Osc(string)) = self.acts.last() else {
            return None;
        };
        Some(string)
    }
}

#[derive(Debug)]
pub struct Divider {
    reader: Reader,
    state: State,
    offset: usize,
    held: Vec<u8>,
    acts: Vec<Act>,
    escape_after_a_string: Option<usize>,
    is_inside_a_character: bool,
}

impl Default for Divider {
    fn default() -> Self {
        Self {
            reader: Reader::default(),
            state: State::Text,
            offset: 0,
            held: Vec::new(),
            acts: Vec::new(),
            escape_after_a_string: None,
            is_inside_a_character: false,
        }
    }
}

impl Divider {
    pub fn steps_in(&mut self, bytes: &[u8]) -> Vec<Step> {
        let mut steps = Vec::new();
        for byte in bytes {
            self.take(*byte, &mut steps);
        }
        steps
    }

    #[must_use]
    pub fn bytes_that_wait(&self) -> usize {
        self.held.len()
    }

    fn take(&mut self, byte: u8, steps: &mut Vec<Step>) {
        let class = class_of(byte);
        let before = self.state;
        self.end_a_string_that_is_cut_by(class, steps);
        if class == Class::High && is_inside_a_sequence(before) {
            self.acts.push(Act::SequenceCutOffByAByte);
            steps.push(self.end_the_step(self.held.len(), false));
        }
        let ends_a_string = self.escape_after_a_string.is_some() && class == Class::Backslash;
        if class == Class::Escape && is_inside_a_string(before) {
            self.escape_after_a_string = Some(self.held.len());
        } else if class != Class::Dropped {
            self.escape_after_a_string = None;
        }
        self.state = next_state(before, class);
        let read = self.reader.step(byte);
        if read.mark_first {
            steps.push(self.end_the_step(self.held.len(), false));
            self.acts.push(Act::Character(char::REPLACEMENT_CHARACTER));
        }
        self.held.push(byte);
        self.is_inside_a_character = match class {
            Class::High => read.event == Event::Nothing,
            Class::Dropped => self.is_inside_a_character,
            Class::ControlByte
            | Class::Bell
            | Class::Cancel
            | Class::Escape
            | Class::Intermediate
            | Class::Parameter
            | Class::Mark
            | Class::OpensControl
            | Class::OpensOsc
            | Class::OpensDcs
            | Class::OpensIgnored
            | Class::Backslash
            | Class::Final => false,
        };
        if class == Class::Cancel && is_inside_a_string(before) {
            self.acts.push(Act::StringCutOff);
        } else if ends_a_string && before == State::Escape {
            self.acts.push(Act::IgnoredString);
        } else {
            self.note(read.event);
        }
        if self.state == State::Text && !self.is_inside_a_character {
            steps.push(self.end_the_step(self.held.len(), true));
        }
    }

    fn end_a_string_that_is_cut_by(&mut self, class: Class, steps: &mut Vec<Step>) {
        if class == Class::Backslash || class == Class::Dropped {
            return;
        }
        if let Some(escape) = self.escape_after_a_string.take() {
            self.acts.push(Act::StringCutOff);
            steps.push(self.end_the_step(escape, false));
        }
    }

    fn note(&mut self, event: Event) {
        let sequence = *self.reader.sequence();
        self.acts.push(match event {
            Event::Nothing | Event::LackedMemory => return,
            Event::Character(character) => Act::Character(character),
            Event::Control(byte) => Act::Control(byte),
            Event::Escape(last) => Act::Escape(sequence, last),
            Event::ControlSequence(last) => Act::ControlSequence(sequence, last),
            Event::Osc(string) => Act::Osc(string),
            Event::Dcs(string) => Act::Dcs(string),
        });
    }

    fn end_the_step(&mut self, end: usize, ends_in_text: bool) -> Step {
        let rest = self.held.split_off(end);
        let bytes = mem::replace(&mut self.held, rest);
        let offset = self.offset;
        self.offset += bytes.len();
        Step {
            offset,
            bytes,
            acts: mem::take(&mut self.acts),
            ends_in_text,
        }
    }
}

fn is_inside_a_string(state: State) -> bool {
    [State::Osc, State::Dcs, State::IgnoredString].contains(&state)
}

fn is_inside_a_sequence(state: State) -> bool {
    [
        State::Escape,
        State::OscEscape,
        State::DcsEscape,
        State::EscapeIntermediate,
        State::ControlSequence,
        State::ControlParameters,
        State::ControlIntermediate,
        State::ControlIgnored,
    ]
    .contains(&state)
}

#[cfg(test)]
mod tests {
    use super::{Act, Divider, Step};

    fn steps_of(bytes: &[u8]) -> Vec<Step> {
        Divider::default().steps_in(bytes)
    }

    fn bytes_of(steps: &[Step]) -> Vec<&[u8]> {
        steps.iter().map(|step| step.bytes.as_slice()).collect()
    }

    #[test]
    fn each_character_and_each_sequence_is_a_step_with_its_place() {
        let steps = steps_of("a한\x1B[1mb".as_bytes());
        assert_eq!(
            bytes_of(&steps),
            [b"a".as_slice(), "한".as_bytes(), b"\x1B[1m", b"b"]
        );
        assert_eq!(
            steps.iter().map(|step| step.offset).collect::<Vec<_>>(),
            [0, 1, 4, 8]
        );
        assert!(steps.iter().all(|step| step.ends_in_text));
    }

    #[test]
    fn a_string_that_another_sequence_cuts_off_is_a_step_of_its_own() {
        let steps = steps_of(b"\x1B]2;two\x1B[1m");
        assert_eq!(bytes_of(&steps), [b"\x1B]2;two".as_slice(), b"\x1B[1m"]);
        assert_eq!(steps[0].acts, [Act::StringCutOff]);
        assert!(!steps[0].ends_in_text);
        assert!(steps[1].sequence_alone().is_some());
    }

    #[test]
    fn a_string_that_cancel_cuts_off_ends_in_text() {
        for start in [b"\x1B]2;x".as_slice(), b"\x1BP$qm", b"\x1B_x"] {
            let steps = steps_of(&[start, b"\x18"].concat());
            assert_eq!(steps.len(), 1);
            assert_eq!(steps[0].acts, [Act::StringCutOff]);
            assert!(steps[0].ends_in_text);
        }
    }

    #[test]
    fn a_string_that_is_ended_is_told_with_its_kind() {
        assert_eq!(
            steps_of(b"\x1B]2;x\x1B\\")[0].acts,
            [Act::Osc(b"2;x".to_vec())]
        );
        assert_eq!(
            steps_of(b"\x1BP$qm\x1B\\")[0].acts,
            [Act::Dcs(b"$qm".to_vec())]
        );
        assert_eq!(steps_of(b"\x1B_x\x1B\\")[0].acts, [Act::IgnoredString]);
    }

    #[test]
    fn a_sequence_that_a_byte_from_80_on_cuts_off_is_a_step_of_its_own() {
        let steps = steps_of("\x1B[3한".as_bytes());
        assert_eq!(bytes_of(&steps), [b"\x1B[3".as_slice(), "한".as_bytes()]);
        assert_eq!(steps[0].acts, [Act::SequenceCutOffByAByte]);
    }

    #[test]
    fn a_faulty_character_is_a_step_without_the_byte_after_it() {
        let steps = steps_of(b"\xE1\x84_");
        assert_eq!(bytes_of(&steps), [b"\xE1\x84".as_slice(), b"_"]);
        assert_eq!(
            steps[1].acts,
            [
                Act::Character(char::REPLACEMENT_CHARACTER),
                Act::Character('_')
            ]
        );
    }

    #[test]
    fn what_is_still_open_waits() {
        let mut divider = Divider::default();
        assert_eq!(divider.steps_in(b"a\x1B[3").len(), 1);
        assert_eq!(divider.bytes_that_wait(), 3);
        assert_eq!(bytes_of(&divider.steps_in(b"1m")), [b"\x1B[31m"]);
    }
}
