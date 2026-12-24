use std::array;

use crate::place::Span;
use crate::refusal::Refusal;
use crate::state::{PartOfTheState, StateWriter};

const STOPS_IN_A_BYTE: usize = 8;
const MOST_STOPS: usize = 1_000;
const COLUMNS_BETWEEN_STOPS: usize = 8;

#[derive(Debug)]
pub struct TabStops {
    stops: [bool; MOST_STOPS],
}

impl Default for TabStops {
    fn default() -> Self {
        Self {
            stops: array::from_fn(has_a_stop_from_the_start),
        }
    }
}

fn has_a_stop_from_the_start(column: usize) -> bool {
    column > 0 && column.is_multiple_of(COLUMNS_BETWEEN_STOPS)
}

impl TabStops {
    pub fn set(&mut self, column: u16, stands: bool) {
        if let Some(stop) = self.stops.get_mut(usize::from(column)) {
            *stop = stands;
        }
    }

    pub fn take_all_away(&mut self) {
        self.stops.fill(false);
    }

    pub fn set_anew_in(&mut self, added_columns: Span) {
        let stops = self.stops.iter_mut().enumerate();
        for (column, stop) in stops
            .take(usize::from(added_columns.end))
            .skip(usize::from(added_columns.first))
        {
            *stop = has_a_stop_from_the_start(column);
        }
    }

    pub fn counted_from_the_left(&self, columns: Span, count: u16) -> Option<u16> {
        columns
            .numbers()
            .filter(|column| self.stands_at(*column))
            .nth(usize::from(count.saturating_sub(1)))
    }

    pub fn counted_from_the_right(&self, columns: Span, count: u16) -> Option<u16> {
        columns
            .numbers()
            .rev()
            .filter(|column| self.stands_at(*column))
            .nth(usize::from(count.saturating_sub(1)))
    }

    fn stands_at(&self, column: u16) -> bool {
        self.stops
            .get(usize::from(column))
            .copied()
            .unwrap_or(false)
    }
}

impl PartOfTheState for TabStops {
    fn write_to(&self, state: &mut StateWriter) {
        for stops in self.stops.chunks(STOPS_IN_A_BYTE) {
            let byte = stops
                .iter()
                .rev()
                .fold(0, |byte, stop| byte << 1 | u8::from(*stop));
            byte.write_to(state);
        }
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let mut stops = [false; MOST_STOPS];
        for some in stops.chunks_mut(STOPS_IN_A_BYTE) {
            let mut byte = u8::read_from(state)?;
            for stop in some {
                *stop = byte & 1 == 1;
                byte >>= 1;
            }
        }
        Ok(Self { stops })
    }
}
