mod runs;

use crate::look::Look;
use crate::look_table::LookNumber;
use crate::points::Points;
use crate::refusal::Refusal;
use crate::state::{Choice, PartOfTheState, StateWriter, demand, next_bytes};
pub(crate) use runs::{
    CELLS_OF_A_STEP, count_of_letters_in, has_a_look, is_blank, is_empty, place_of_a_second_half,
    sum_of_the_further_points,
};

const BITS_OF_ASCII: u64 = 0x7F;
const FIRST_BIT_OF_THE_LOOK: u32 = 32;
const FIRST_BIT_OF_THE_COUNT: u32 = 56;
const BITS_OF_THE_LOOK: u64 = 0xFFFF << FIRST_BIT_OF_THE_LOOK;
const ONE_CELL: u64 = 1 << 48;
const FIRST_OF_TWO: u64 = 1 << 49;
const SECOND_OF_TWO: u64 = 1 << 50;
const BITS_OF_THE_KIND: u64 = ONE_CELL | FIRST_OF_TWO | SECOND_OF_TWO;

const BITS_OF_THE_KIND_IN_THE_STATE: u8 = 4;
const BITS_THAT_NAME_THE_KIND: u8 = 0x0F;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Empty,
    OneCell,
    FirstOfTwo,
    SecondOfTwo,
}

impl Kind {
    fn bit(self) -> u64 {
        match self {
            Self::Empty => 0,
            Self::OneCell => ONE_CELL,
            Self::FirstOfTwo => FIRST_OF_TWO,
            Self::SecondOfTwo => SECOND_OF_TWO,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell(u64);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ReadCell {
    pub kind: Kind,
    pub points: Points,
    pub look: Look,
}

impl Cell {
    pub(crate) fn empty(look: LookNumber) -> Self {
        Self(u64::from(look.number()) << FIRST_BIT_OF_THE_LOOK)
    }

    pub(crate) fn of_one(character: char, look: LookNumber) -> Self {
        Self(Self::empty(look).0 | ONE_CELL | u64::from(character))
    }

    pub(crate) fn of_a_letter(letter: u8, look: LookNumber) -> Self {
        Self(Self::empty(look).0 | ONE_CELL | u64::from(letter))
    }

    pub(crate) fn is_a_letter_alone(self) -> bool {
        self.0 & !(BITS_OF_THE_LOOK | BITS_OF_ASCII) == ONE_CELL
    }

    pub(crate) fn first_of_two(character: char, look: LookNumber) -> Self {
        Self(Self::empty(look).0 | FIRST_OF_TWO | u64::from(character))
    }

    pub(crate) fn is_the_first_of_two(self) -> bool {
        self.0 & FIRST_OF_TWO != 0
    }

    pub(crate) fn second_of_two(look: LookNumber) -> Self {
        Self(Self::empty(look).0 | SECOND_OF_TWO)
    }

    #[must_use]
    pub fn kind(self) -> Kind {
        match self.0 & BITS_OF_THE_KIND {
            ONE_CELL => Kind::OneCell,
            FIRST_OF_TWO => Kind::FirstOfTwo,
            SECOND_OF_TWO => Kind::SecondOfTwo,
            _ => Kind::Empty,
        }
    }

    #[must_use]
    pub fn look(self) -> LookNumber {
        let [_, _, _, _, low, high, _, _] = self.0.to_le_bytes();
        LookNumber::of(u16::from_le_bytes([low, high]))
    }

    #[must_use]
    pub fn character(self) -> Option<char> {
        if self.0 & (ONE_CELL | FIRST_OF_TWO) == 0 {
            return None;
        }
        let [low, middle, high, highest, ..] = self.0.to_le_bytes();
        char::from_u32(u32::from_le_bytes([low, middle, high, highest]))
    }

    pub(crate) fn lowest_byte_of_the_character(self) -> u8 {
        let [low, ..] = self.0.to_le_bytes();
        low
    }

    #[must_use]
    pub fn further_points(self) -> u8 {
        let [.., count] = self.0.to_le_bytes();
        count
    }

    pub(crate) fn take_further_points(&mut self, count: u8) {
        let more = count.min(u8::MAX - self.further_points());
        self.0 += u64::from(more) << FIRST_BIT_OF_THE_COUNT;
    }
}

impl Choice for Kind {
    const EVERY: &'static [Self] = &[
        Self::Empty,
        Self::OneCell,
        Self::FirstOfTwo,
        Self::SecondOfTwo,
    ];
}

impl PartOfTheState for Cell {
    fn write_to(&self, state: &mut StateWriter) {
        let [
            low,
            middle,
            high,
            _,
            low_of_the_look,
            high_of_the_look,
            _,
            count,
        ] = self.0.to_le_bytes();
        state.put(&[
            low,
            middle,
            high,
            self.kind().number() | count << BITS_OF_THE_KIND_IN_THE_STATE,
            low_of_the_look,
            high_of_the_look,
        ]);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let [low, middle, high, kind_and_count] = next_bytes(state)?;
        let character =
            char::from_u32(u32::from_le_bytes([low, middle, high, 0])).ok_or(Refusal::NotTaken)?;
        let look = LookNumber::read_from(state)?;
        let kind = Kind::numbered(kind_and_count & BITS_THAT_NAME_THE_KIND)?;
        let further_points = kind_and_count >> BITS_OF_THE_KIND_IN_THE_STATE;
        demand(match kind {
            Kind::OneCell | Kind::FirstOfTwo => !character.is_control(),
            Kind::Empty | Kind::SecondOfTwo => character == '\0' && further_points == 0,
        })?;
        let mut cell = Self(Self::empty(look).0 | kind.bit() | u64::from(character));
        cell.take_further_points(further_points);
        Ok(cell)
    }
}

#[cfg(test)]
mod tests {
    use super::{Cell, Kind};
    use crate::look_table::LookNumber;

    #[test]
    fn a_cell_takes_8_bytes() {
        assert_eq!(size_of::<Cell>(), 8);
    }

    #[test]
    fn a_cell_keeps_its_largest_parts_apart() {
        let look = LookNumber::of(u16::MAX);
        let mut cell = Cell::first_of_two(char::MAX, look);
        cell.take_further_points(15);
        cell.take_further_points(u8::MAX);
        assert_eq!(cell.kind(), Kind::FirstOfTwo);
        assert_eq!(cell.character(), Some(char::MAX));
        assert_eq!(cell.look(), look);
        assert_eq!(cell.further_points(), u8::MAX);
    }

    #[test]
    fn a_cell_without_a_character_of_its_own_has_none() {
        for (cell, kind) in [
            (Cell::empty(LookNumber::DEFAULT), Kind::Empty),
            (Cell::second_of_two(LookNumber::of(7)), Kind::SecondOfTwo),
        ] {
            assert_eq!(cell.kind(), kind);
            assert_eq!(cell.character(), None);
        }
    }
}
