use super::{
    BYTES_THAT_OPEN_A_STRING, LIMIT_OF_A_CLIPBOARD, MOST_INTERMEDIATES, MOST_PARAMETERS, Parameter,
    Reader, Sequence,
};
use crate::refusal::Refusal;
use crate::state::{
    Choice, PartOfTheState, StateWriter, bytes_of_at_most, count_of_at_most, demand, next_bytes,
};
use crate::utf8::Decoder;
use hanji_engine_rules::State;

impl Choice for State {
    const EVERY: &'static [Self] = &[
        Self::Text,
        Self::Escape,
        Self::EscapeIntermediate,
        Self::ControlSequence,
        Self::ControlParameters,
        Self::ControlIntermediate,
        Self::ControlIgnored,
        Self::Osc,
        Self::OscEscape,
        Self::Dcs,
        Self::DcsEscape,
        Self::IgnoredString,
    ];
}

impl PartOfTheState for Parameter {
    fn write_to(&self, state: &mut StateWriter) {
        self.value.write_to(state);
        self.given.write_to(state);
        self.after_a_colon.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            value: u16::read_from(state)?,
            given: bool::read_from(state)?,
            after_a_colon: bool::read_from(state)?,
        })
    }
}

impl PartOfTheState for Sequence {
    fn write_to(&self, state: &mut StateWriter) {
        self.mark.write_to(state);
        state.put_a_count(self.parameter_count);
        for parameter in self.parameters() {
            parameter.write_to(state);
        }
        state.put_a_count(self.intermediate_count);
        state.put(&self.intermediates);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let mut sequence = Self {
            mark: Option::read_from(state)?,
            parameter_count: count_of_at_most(state, MOST_PARAMETERS + 1)?,
            ..Self::default()
        };
        for parameter in sequence
            .parameters
            .iter_mut()
            .take(sequence.parameter_count)
        {
            *parameter = Parameter::read_from(state)?;
        }
        sequence.intermediate_count = count_of_at_most(state, MOST_INTERMEDIATES + 1)?;
        sequence.intermediates = next_bytes(state)?;
        Ok(sequence)
    }
}

impl Reader {
    fn is_inside_a_string(&self) -> bool {
        match self.state {
            State::Osc | State::OscEscape | State::Dcs | State::DcsEscape => true,
            State::Text
            | State::Escape
            | State::EscapeIntermediate
            | State::ControlSequence
            | State::ControlParameters
            | State::ControlIntermediate
            | State::ControlIgnored
            | State::IgnoredString => false,
        }
    }

    fn read_the_open_string(&mut self, state: &mut &[u8]) -> Result<(), Refusal> {
        self.bytes_since_a_string_began =
            usize::try_from(u64::read_from(state)?).unwrap_or(usize::MAX);
        self.string = bytes_of_at_most(state, LIMIT_OF_A_CLIPBOARD)?;
        self.string_is_whole = true;
        let bytes_with_the_opening = self.string.len() + BYTES_THAT_OPEN_A_STRING;
        demand(
            self.is_inside_a_string()
                && bytes_with_the_opening <= self.limit_of_the_open_string()
                && bytes_with_the_opening <= self.bytes_since_a_string_began
                && !self.string.iter().any(u8::is_ascii_control),
        )
    }
}

impl PartOfTheState for Reader {
    fn write_to(&self, state: &mut StateWriter) {
        self.state.write_to(state);
        self.character.write_to(state);
        self.sequence.write_to(state);
        let has_an_open_string = self.string_is_whole && self.is_inside_a_string();
        has_an_open_string.write_to(state);
        if has_an_open_string {
            u64::try_from(self.bytes_since_a_string_began)
                .unwrap_or(u64::MAX)
                .write_to(state);
            state.put_with_the_length(&self.string);
        }
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let mut reader = Self {
            state: State::read_from(state)?,
            character: Decoder::read_from(state)?,
            sequence: Sequence::read_from(state)?,
            ..Self::default()
        };
        demand(reader.state == State::Text || !reader.character.is_waiting())?;
        if bool::read_from(state)? {
            reader.read_the_open_string(state)?;
        }
        Ok(reader)
    }
}
