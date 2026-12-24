mod values;

use std::collections::TryReserveError;

use crate::copying::copy_of_bytes;
use crate::refusal::Refusal;
use hanji_engine_rules::fits;

const LARGEST_COUNT: u64 = u64::MAX / 2;

#[derive(Debug, Default)]
pub struct StateWriter {
    bytes: Vec<u8>,
    count: usize,
}

impl StateWriter {
    pub fn with_room_for(count: usize) -> Result<Self, TryReserveError> {
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(count)?;
        Ok(Self { bytes, count: 0 })
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    pub fn put(&mut self, bytes: &[u8]) {
        self.count += bytes.len();
        if fits(self.bytes.len(), bytes.len(), self.bytes.capacity()) {
            self.bytes.extend_from_slice(bytes);
        }
    }

    pub fn put_a_count(&mut self, count: usize) {
        u32::try_from(count).unwrap_or(u32::MAX).write_to(self);
    }

    pub fn put_with_the_length(&mut self, bytes: &[u8]) {
        self.put_a_count(bytes.len());
        self.put(bytes);
    }

    pub fn put_a_text_or_none(&mut self, text: Option<&str>) {
        text.is_some().write_to(self);
        if let Some(text) = text {
            self.put_with_the_length(text.as_bytes());
        }
    }
}

pub trait PartOfTheState: Sized {
    fn write_to(&self, state: &mut StateWriter);
    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal>;
}

pub trait Choice: Copy + PartialEq + 'static {
    const EVERY: &'static [Self];

    fn number(self) -> u8 {
        Self::EVERY
            .iter()
            .position(|choice| *choice == self)
            .and_then(|place| u8::try_from(place).ok())
            .unwrap_or(u8::MAX)
    }

    fn numbered(number: u8) -> Result<Self, Refusal> {
        Self::EVERY
            .get(usize::from(number))
            .copied()
            .ok_or(Refusal::NotTaken)
    }
}

impl<Chosen: Choice> PartOfTheState for Chosen {
    fn write_to(&self, state: &mut StateWriter) {
        self.number().write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Self::numbered(u8::read_from(state)?)
    }
}

impl Choice for bool {
    const EVERY: &'static [Self] = &[false, true];
}

impl PartOfTheState for u8 {
    fn write_to(&self, state: &mut StateWriter) {
        state.put(&self.to_le_bytes());
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self::from_le_bytes(next_bytes(state)?))
    }
}

impl PartOfTheState for u16 {
    fn write_to(&self, state: &mut StateWriter) {
        state.put(&self.to_le_bytes());
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self::from_le_bytes(next_bytes(state)?))
    }
}

impl PartOfTheState for u32 {
    fn write_to(&self, state: &mut StateWriter) {
        state.put(&self.to_le_bytes());
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self::from_le_bytes(next_bytes(state)?))
    }
}

impl PartOfTheState for u64 {
    fn write_to(&self, state: &mut StateWriter) {
        state.put(&self.to_le_bytes());
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let number = Self::from_le_bytes(next_bytes(state)?);
        demand(number <= LARGEST_COUNT)?;
        Ok(number)
    }
}

impl PartOfTheState for char {
    fn write_to(&self, state: &mut StateWriter) {
        u32::from(*self).write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Self::from_u32(u32::read_from(state)?).ok_or(Refusal::NotTaken)
    }
}

impl<Part: PartOfTheState> PartOfTheState for Option<Part> {
    fn write_to(&self, state: &mut StateWriter) {
        self.is_some().write_to(state);
        if let Some(part) = self {
            part.write_to(state);
        }
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        when_it_is_there(state, Part::read_from)
    }
}

pub fn demand(holds: bool) -> Result<(), Refusal> {
    if holds {
        Ok(())
    } else {
        Err(Refusal::NotTaken)
    }
}

pub fn when_it_is_there<Part>(
    state: &mut &[u8],
    read: impl FnOnce(&mut &[u8]) -> Result<Part, Refusal>,
) -> Result<Option<Part>, Refusal> {
    if bool::read_from(state)? {
        Ok(Some(read(state)?))
    } else {
        Ok(None)
    }
}

pub fn next_bytes<const COUNT: usize>(state: &mut &[u8]) -> Result<[u8; COUNT], Refusal> {
    let (bytes, rest) = state.split_first_chunk().ok_or(Refusal::NotTaken)?;
    *state = rest;
    Ok(*bytes)
}

pub fn count_of_at_most(state: &mut &[u8], most: usize) -> Result<usize, Refusal> {
    let count = usize::try_from(u32::read_from(state)?).unwrap_or(usize::MAX);
    demand(count <= most)?;
    Ok(count)
}

pub fn bytes_of_at_most(state: &mut &[u8], most: usize) -> Result<Vec<u8>, Refusal> {
    let count = count_of_at_most(state, most)?;
    let (bytes, rest) = state.split_at_checked(count).ok_or(Refusal::NotTaken)?;
    let copy = copy_of_bytes(bytes)?;
    *state = rest;
    Ok(copy)
}

pub fn text_of_at_most(state: &mut &[u8], most: usize) -> Result<String, Refusal> {
    let Ok(text) = String::from_utf8(bytes_of_at_most(state, most)?) else {
        return Err(Refusal::NotTaken);
    };
    Ok(text)
}

pub fn line_of_at_most(state: &mut &[u8], most: usize) -> Result<String, Refusal> {
    let line = text_of_at_most(state, most)?;
    demand(!line.contains(char::is_control))?;
    Ok(line)
}
