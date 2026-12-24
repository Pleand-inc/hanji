use std::ops::Range;

use crate::contents::text::{Letter, MOST_BYTES_OF_AN_ADDRESS, Position};
use crate::contents::{Contents, MOST_ROWS_OF_A_READ};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Run {
    Word,
    Line,
    Address,
}

impl Run {
    fn holds(self, letter: &Letter) -> bool {
        match self {
            Self::Word => letter.is_in_a_word(),
            Self::Line => true,
            Self::Address => letter.may_be_in_an_address(),
        }
    }

    fn is_longer_than_needed(self, letters: usize) -> bool {
        match self {
            Self::Word | Self::Line => false,
            Self::Address => letters > MOST_BYTES_OF_AN_ADDRESS,
        }
    }
}

impl Contents {
    pub fn misses_rows_of(&mut self, run: Run, position: Position) -> bool {
        if !self.has_the_run_at(run, position) {
            return false;
        }
        let missing_before = self.missing_row_before(run, position);
        let missing_after = self.missing_row_after(run, position);
        let looked_at = if self.looked_at.contains(&position.row) {
            self.looked_at.clone()
        } else {
            position.row..position.row + 1
        };
        let further = (looked_at.end - looked_at.start)
            .max(self.count_of_rows())
            .min(MOST_ROWS_OF_A_READ);
        self.looked_at = Range {
            start: missing_before
                .filter(|row| *row < looked_at.start)
                .map_or(looked_at.start, |row| (row + 1).saturating_sub(further)),
            end: missing_after
                .filter(|row| *row >= looked_at.end)
                .map_or(looked_at.end, |row| row + further),
        };
        missing_before.is_some() || missing_after.is_some()
    }

    fn has_the_run_at(&self, run: Run, position: Position) -> bool {
        let Some(row) = self.row(position.row) else {
            return false;
        };
        let is_linked = row.address_at(position.column).is_some();
        match run {
            Run::Line => true,
            Run::Address if is_linked => false,
            Run::Word | Run::Address => self
                .letters_of_the_row(position.row)
                .iter()
                .any(|letter| letter.span.holds(position) && run.holds(letter)),
        }
    }

    fn missing_row_before(&self, run: Run, position: Position) -> Option<u64> {
        let mut number = position.row;
        let mut seen = 0;
        loop {
            let mut letters = self.letters_of_the_row(number);
            letters.retain(|letter| letter.span.start <= position);
            seen += letters.len();
            if !letters.iter().all(|letter| run.holds(letter)) || run.is_longer_than_needed(seen) {
                return None;
            }
            number = number
                .checked_sub(1)
                .filter(|before| *before >= self.number_of_the_oldest_row)?;
            match self.row(number) {
                None => return Some(number),
                Some(before) if !before.ends_softly => return None,
                Some(_) => {}
            }
        }
    }

    fn missing_row_after(&self, run: Run, position: Position) -> Option<u64> {
        let mut number = position.row;
        let mut seen = 0;
        loop {
            let mut letters = self.letters_of_the_row(number);
            letters.retain(|letter| position < letter.span.end);
            seen += letters.len();
            if !letters.iter().all(|letter| run.holds(letter)) || run.is_longer_than_needed(seen) {
                return None;
            }
            self.row(number).filter(|row| row.ends_softly)?;
            number += 1;
            if self.row(number).is_none() {
                return (number < self.number_of_the_first_row()).then_some(number);
            }
        }
    }

    #[must_use]
    pub fn may_still_get_rows(&self) -> bool {
        self.asked.is_some() || self.wanted_rows().is_some()
    }

    pub fn looks_at_no_run(&mut self) {
        if self.looked_at.is_empty() {
            return;
        }
        self.looked_at = 0..0;
        if !self.is_in_the_history() {
            self.rests_until_the_view_moves = false;
        }
        self.drop_the_rows_far_from_the_view();
    }
}
