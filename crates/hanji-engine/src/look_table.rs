mod state;

use std::collections::TryReserveError;

use crate::grid::Grid;
use crate::growing::{Growth, make_room_for_one};
use crate::index::Index;
use crate::look::Look;

const ODD_NUMBER_OF_THE_GOLDEN_RATIO: u64 = 0x9E37_79B9_7F4A_7C15;
const MOST_LOOKS_BESIDE_THE_DEFAULT: usize = 65_534;
const GROWTH: Growth = Growth {
    fewest: 16,
    most: MOST_LOOKS_BESIDE_THE_DEFAULT,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct LookNumber(u16);

impl LookNumber {
    pub(crate) const DEFAULT: Self = Self(0);

    pub(crate) fn of(number: u16) -> Self {
        Self(number)
    }

    pub(crate) fn number(self) -> u16 {
        self.0
    }

    fn index(self) -> usize {
        usize::from(self.0)
    }

    fn place(self) -> Option<usize> {
        self.index().checked_sub(1)
    }
}

#[derive(Debug)]
pub struct UsedLooks {
    marks: Vec<bool>,
    count: usize,
}

impl UsedLooks {
    pub fn add(&mut self, grid: &Grid) {
        for row in grid.rows() {
            for cell in row.cells_before_the_blank_ones() {
                if let Some(mark) = self.marks.get_mut(cell.look().index()) {
                    *mark = true;
                }
            }
        }
        self.count = self
            .marks
            .iter()
            .skip(LookNumber::DEFAULT.index() + 1)
            .filter(|mark| **mark)
            .count();
    }

    fn holds(&self, number: LookNumber) -> bool {
        self.marks.get(number.index()).copied().unwrap_or(false)
    }
}

#[derive(Debug)]
pub struct LookTable {
    looks: Vec<Option<Look>>,
    last_lines_of_the_history: Vec<u32>,
    numbers: Index,
    first_place_that_may_be_free: usize,
    may_hold_unused_looks: bool,
    has_no_room_for_another: bool,
}

impl Default for LookTable {
    fn default() -> Self {
        Self {
            looks: Vec::new(),
            last_lines_of_the_history: Vec::new(),
            numbers: Index::default(),
            first_place_that_may_be_free: 0,
            may_hold_unused_looks: true,
            has_no_room_for_another: false,
        }
    }
}

fn look_in(looks: &[Option<Look>], number: LookNumber) -> Option<Look> {
    looks.get(number.place()?).copied().flatten()
}

fn hash_of(look: Look) -> u64 {
    let [first, second] = look.bits();
    mixed(mixed(mixed(first) ^ second))
}

fn mixed(bits: u64) -> u64 {
    let spread_upwards = bits.wrapping_mul(ODD_NUMBER_OF_THE_GOLDEN_RATIO);
    spread_upwards ^ spread_upwards >> (u64::BITS / 2)
}

fn hash_of_the_look_in(looks: &[Option<Look>], number: u16) -> u64 {
    look_in(looks, LookNumber(number)).map_or(0, hash_of)
}

impl LookTable {
    pub fn look(&self, number: LookNumber) -> Look {
        look_in(&self.looks, number).unwrap_or_default()
    }

    pub fn holds(&self, number: LookNumber) -> bool {
        number == LookNumber::DEFAULT || look_in(&self.looks, number).is_some()
    }

    pub fn number_that_stands_for(&self, look: Look) -> Option<LookNumber> {
        if look == Look::default() {
            return Some(LookNumber::DEFAULT);
        }
        self.numbers
            .find(hash_of(look), |number| {
                look_in(&self.looks, LookNumber(number)) == Some(look)
            })
            .map(LookNumber)
    }

    pub fn number_of(&mut self, look: Look) -> Result<Option<LookNumber>, TryReserveError> {
        if let Some(number) = self.number_that_stands_for(look) {
            return Ok(Some(number));
        }
        let Some(place) = self.free_place()? else {
            return Ok(None);
        };
        self.numbers
            .make_room_for_one(|number| hash_of_the_look_in(&self.looks, number))?;
        let (Some(kept), Ok(number)) = (self.looks.get_mut(place), u16::try_from(place + 1)) else {
            return Ok(None);
        };
        *kept = Some(look);
        self.numbers.put(hash_of(look), number);
        Ok(Some(LookNumber(number)))
    }

    fn free_place(&mut self) -> Result<Option<usize>, TryReserveError> {
        while self
            .looks
            .get(self.first_place_that_may_be_free)
            .is_some_and(Option::is_some)
        {
            self.first_place_that_may_be_free += 1;
        }
        let place = self.first_place_that_may_be_free;
        if place >= MOST_LOOKS_BESIDE_THE_DEFAULT {
            return Ok(None);
        }
        if place == self.looks.len() {
            make_room_for_one(&mut self.looks, GROWTH)?;
            make_room_for_one(&mut self.last_lines_of_the_history, GROWTH)?;
            self.looks.push(None);
            self.last_lines_of_the_history.push(0);
        }
        Ok(Some(place))
    }

    pub fn note_that_a_look_may_be_unused(&mut self) {
        self.may_hold_unused_looks = true;
        self.has_no_room_for_another = false;
    }

    pub fn note_that_looks_went_to_the_history(&mut self) {
        self.has_no_room_for_another = false;
    }

    pub fn note_that_the_search_for_room_ended(&mut self) {
        self.has_no_room_for_another = self.is_full();
    }

    pub fn may_hold_unused_looks(&self) -> bool {
        self.may_hold_unused_looks
    }

    pub fn may_make_room(&self) -> bool {
        !self.has_no_room_for_another
    }

    fn is_full(&self) -> bool {
        self.numbers.count() >= MOST_LOOKS_BESIDE_THE_DEFAULT
    }

    pub fn is_full_with_looks_beside(&self, used: &UsedLooks) -> bool {
        self.is_full() && used.count < self.numbers.count()
    }

    pub fn no_look_used(&self) -> Result<UsedLooks, TryReserveError> {
        let count = self.looks.len() + 1;
        let mut marks = Vec::new();
        marks.try_reserve_exact(count)?;
        marks.resize(count, false);
        Ok(UsedLooks { marks, count: 0 })
    }

    pub fn count_with_the_default(&self) -> usize {
        self.numbers.count() + 1
    }

    pub fn note_the_last_line(&mut self, number: LookNumber, line: u32) {
        if let Some(place) = number.place()
            && let Some(last_line) = self.last_lines_of_the_history.get_mut(place)
        {
            *last_line = line;
        }
    }

    pub fn forget_the_last_lines(&mut self, line_that_went: u32) {
        self.last_lines_of_the_history.fill(line_that_went);
    }

    pub fn is_in_no_later_line(&self, number: LookNumber, line: u32) -> bool {
        number
            .place()
            .and_then(|place| self.last_lines_of_the_history.get(place))
            .is_some_and(|last_line| *last_line == line)
    }

    pub fn keep_only(&mut self, used: &UsedLooks, is_kept: impl Fn(u32) -> bool) {
        self.may_hold_unused_looks = false;
        self.first_place_that_may_be_free = 0;
        for number in (1..=MOST_LOOKS_BESIDE_THE_DEFAULT)
            .take(self.looks.len())
            .filter_map(|number| u16::try_from(number).ok())
            .map(LookNumber)
        {
            let is_in_the_history = number
                .place()
                .and_then(|place| self.last_lines_of_the_history.get(place))
                .is_some_and(|last_line| is_kept(*last_line));
            if !used.holds(number) && !is_in_the_history && self.free(number) {
                self.may_hold_unused_looks = true;
            }
        }
    }

    pub fn free_when_unused(&mut self, number: LookNumber, used: &UsedLooks) {
        if !used.holds(number)
            && self.free(number)
            && let Some(place) = number.place()
        {
            self.first_place_that_may_be_free = self.first_place_that_may_be_free.min(place);
        }
    }

    fn free(&mut self, number: LookNumber) -> bool {
        if look_in(&self.looks, number).is_none() {
            return false;
        }
        self.numbers
            .remove(number.0, |number| hash_of_the_look_in(&self.looks, number));
        number
            .place()
            .and_then(|place| self.looks.get_mut(place))
            .and_then(Option::take)
            .is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::hash_of;
    use crate::look::{Color, Look};
    use std::collections::BTreeSet;

    const SLOTS: u64 = 512;
    const FEWEST_SLOTS_OF_256_LOOKS: usize = 128;

    #[test]
    fn looks_that_differ_in_one_part_of_a_color_spread_over_the_slots() {
        let colors: [fn(u8) -> Color; 4] = [
            Color::OfThePalette,
            |red| Color::Direct {
                red,
                green: 0,
                blue: 0,
            },
            |green| Color::Direct {
                red: 0,
                green,
                blue: 0,
            },
            |blue| Color::Direct {
                red: 0,
                green: 0,
                blue,
            },
        ];
        let painted: [fn(Color) -> Look; 3] = [
            |text| Look {
                text,
                ..Look::default()
            },
            |background| Look {
                background,
                ..Look::default()
            },
            |color_of_the_underline| Look {
                color_of_the_underline,
                ..Look::default()
            },
        ];
        for look_of in painted {
            for color_of in colors {
                let slots: BTreeSet<u64> = (0..=u8::MAX)
                    .map(|part| hash_of(look_of(color_of(part))) % SLOTS)
                    .collect();
                assert!(slots.len() >= FEWEST_SLOTS_OF_256_LOOKS, "{}", slots.len());
            }
        }
    }
}
