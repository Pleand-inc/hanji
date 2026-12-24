mod runs;
mod sequences;
mod state;

use std::collections::TryReserveError;
use std::mem;

use hanji_engine_rules::{Action, Class, State, action_of, class_of, next_state, parameter_after};

use crate::growing::{Growth, make_room_for_one};
use crate::utf8::{Decoder, Then};
pub(crate) use runs::{characters_beyond_ascii_at_the_start_of, letters_at_the_start_of};

const MOST_PARAMETERS: usize = 24;
const MOST_INTERMEDIATES: usize = 2;
pub(crate) const LIMIT_OF_A_STRING: usize = 4_096;
pub(crate) const LIMIT_OF_A_CLIPBOARD: usize = 1_400_000;
const START_OF_A_CLIPBOARD: &[u8] = b"52;";
const BYTES_THAT_OPEN_A_STRING: usize = 2;
const FEWEST_BYTES_OF_A_STRING: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Parameter {
    pub value: u16,
    pub given: bool,
    pub after_a_colon: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Sequence {
    mark: Option<u8>,
    parameters: [Parameter; MOST_PARAMETERS],
    parameter_count: usize,
    intermediates: [u8; MOST_INTERMEDIATES],
    intermediate_count: usize,
}

impl Sequence {
    #[must_use]
    pub fn mark(&self) -> Option<u8> {
        self.mark
    }

    #[must_use]
    pub fn parameters(&self) -> &[Parameter] {
        self.parameters
            .get(..self.parameter_count)
            .unwrap_or(&self.parameters)
    }

    #[must_use]
    pub fn intermediates(&self) -> &[u8] {
        self.intermediates
            .get(..self.intermediate_count)
            .unwrap_or(&self.intermediates)
    }

    fn is_within_its_limits(&self) -> bool {
        self.parameter_count <= MOST_PARAMETERS && self.intermediate_count <= MOST_INTERMEDIATES
    }

    fn take_the_mark(&mut self, byte: u8) {
        self.mark = Some(byte);
    }

    fn collect(&mut self, byte: u8) {
        if let Some(place) = self.intermediates.get_mut(self.intermediate_count) {
            *place = byte;
        }
        if self.intermediate_count <= MOST_INTERMEDIATES {
            self.intermediate_count += 1;
        }
    }

    fn take(&mut self, byte: u8) {
        match byte {
            b'0'..=b'9' => self.add_a_digit(byte - b'0'),
            b':' => self.begin_a_parameter(true),
            b';' => self.begin_a_parameter(false),
            0x00..=0x2F | 0x3C..=0xFF => {}
        }
    }

    fn add_a_digit(&mut self, digit: u8) {
        if let Some(parameter) = self.open_parameter() {
            parameter.value = parameter_after(parameter.value, u16::from(digit));
            parameter.given = true;
        }
    }

    fn begin_a_parameter(&mut self, after_a_colon: bool) {
        if self.parameter_count == 0 {
            self.parameter_count = 1;
        }
        if self.parameter_count <= MOST_PARAMETERS {
            self.parameter_count += 1;
        }
        if let Some(parameter) = self.open_parameter() {
            parameter.after_a_colon = after_a_colon;
        }
    }

    fn open_parameter(&mut self) -> Option<&mut Parameter> {
        if self.parameter_count == 0 {
            self.parameter_count = 1;
        }
        self.parameters.get_mut(self.parameter_count - 1)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Event {
    Nothing,
    Character(char),
    Control(u8),
    Escape(u8),
    ControlSequence(u8),
    Osc(Vec<u8>),
    Dcs(Vec<u8>),
    LackedMemory,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Step {
    pub mark_first: bool,
    pub event: Event,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Reader {
    state: State,
    character: Decoder,
    sequence: Sequence,
    string: Vec<u8>,
    bytes_since_a_string_began: usize,
    string_is_whole: bool,
}

impl Default for Reader {
    fn default() -> Self {
        Self {
            state: State::Text,
            character: Decoder::default(),
            sequence: Sequence::default(),
            string: Vec::new(),
            bytes_since_a_string_began: 0,
            string_is_whole: false,
        }
    }
}

impl Reader {
    #[must_use]
    pub fn sequence(&self) -> &Sequence {
        &self.sequence
    }

    pub(crate) fn bytes_of_the_string(&self) -> usize {
        self.string.len()
    }

    pub fn step(&mut self, byte: u8) -> Step {
        let class = class_of(byte);
        let action = action_of(self.state, class);
        self.bytes_since_a_string_began = self.bytes_since_a_string_began.saturating_add(1);
        self.state = next_state(self.state, class);
        self.carry_out(action, byte)
    }

    fn carry_out(&mut self, action: Action, byte: u8) -> Step {
        let event = match action {
            Action::Print => return self.read_text(byte),
            Action::Nothing | Action::BeginControl => Event::Nothing,
            Action::Execute => Event::Control(byte),
            Action::BeginEscape => self.begin_a_sequence(),
            Action::BeginString => self.begin_a_string(),
            Action::Collect => self.change_the_sequence(byte, Sequence::collect),
            Action::Parameter => self.change_the_sequence(byte, Sequence::take),
            Action::Mark => self.change_the_sequence(byte, Sequence::take_the_mark),
            Action::DispatchEscape => self.end_of_a_sequence(Event::Escape(byte)),
            Action::DispatchControl => self.end_of_a_sequence(Event::ControlSequence(byte)),
            Action::Put => self.keep(byte),
            Action::EndOsc => self.end_of_a_string(self.limit_of_an_osc(), Event::Osc),
            Action::EndDcs => self.end_of_a_string(LIMIT_OF_A_STRING, Event::Dcs),
        };
        Step {
            mark_first: class_of(byte) != Class::Dropped && self.character.give_up(),
            event,
        }
    }

    fn read_text(&mut self, byte: u8) -> Step {
        let read = self.character.read(byte);
        Step {
            mark_first: read.mark_first,
            event: match read.then {
                Then::Pending => Event::Nothing,
                Then::Character(character) => Event::Character(character),
            },
        }
    }

    fn begin_a_sequence(&mut self) -> Event {
        self.sequence = Sequence::default();
        Event::Nothing
    }

    fn begin_a_string(&mut self) -> Event {
        self.string = Vec::new();
        self.bytes_since_a_string_began = BYTES_THAT_OPEN_A_STRING;
        self.string_is_whole = true;
        Event::Nothing
    }

    fn change_the_sequence(&mut self, byte: u8, change: fn(&mut Sequence, u8)) -> Event {
        change(&mut self.sequence, byte);
        Event::Nothing
    }

    fn end_of_a_sequence(&self, event: Event) -> Event {
        if self.sequence.is_within_its_limits() {
            event
        } else {
            Event::Nothing
        }
    }

    fn limit_of_an_osc(&self) -> usize {
        if self.string.starts_with(START_OF_A_CLIPBOARD) {
            LIMIT_OF_A_CLIPBOARD
        } else {
            LIMIT_OF_A_STRING
        }
    }

    fn limit_of_the_open_string(&self) -> usize {
        if self.state == State::Osc || self.state == State::OscEscape {
            self.limit_of_an_osc()
        } else {
            LIMIT_OF_A_STRING
        }
    }

    pub(crate) fn needs_room_for(&self, byte: u8) -> bool {
        self.string.len() == self.string.capacity()
            && self.string_is_whole
            && self.bytes_since_a_string_began < self.limit_of_the_open_string()
            && action_of(self.state, class_of(byte)) == Action::Put
    }

    pub(crate) fn make_room(&mut self) -> Result<(), TryReserveError> {
        let growth = Growth {
            fewest: FEWEST_BYTES_OF_A_STRING,
            most: self.limit_of_the_open_string(),
        };
        make_room_for_one(&mut self.string, growth)
    }

    fn keep(&mut self, byte: u8) -> Event {
        if !self.string_is_whole {
            return Event::Nothing;
        }
        if self.bytes_since_a_string_began > self.limit_of_the_open_string() {
            return self.drop_the_string(Event::Nothing);
        }
        if self.make_room().is_err() {
            return self.drop_the_string(Event::LackedMemory);
        }
        self.string.push(byte);
        Event::Nothing
    }

    fn drop_the_string(&mut self, event: Event) -> Event {
        self.string_is_whole = false;
        self.string = Vec::new();
        event
    }

    fn end_of_a_string(&mut self, limit: usize, event_of: fn(Vec<u8>) -> Event) -> Event {
        if self.string_is_whole && self.bytes_since_a_string_began <= limit {
            event_of(mem::take(&mut self.string))
        } else {
            Event::Nothing
        }
    }
}
