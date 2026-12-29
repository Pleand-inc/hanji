use crate::contents::row::KeptRow;
use crate::contents::sought::{FoldedLetter, Sought, letters_of_the_row};
use crate::contents::text::Span;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Occurrence {
    letters_to_the_end_of_the_line: usize,
    span: Span,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct ScanFromTheNewest {
    sought: Sought,
    front_of_the_line: Vec<FoldedLetter>,
    letters_of_the_line: usize,
    overlapping: Vec<Occurrence>,
    matches: Vec<Span>,
}

impl ScanFromTheNewest {
    pub(super) fn of(sought: Sought) -> Self {
        Self {
            sought,
            front_of_the_line: Vec::new(),
            letters_of_the_line: 0,
            overlapping: Vec::new(),
            matches: Vec::new(),
        }
    }

    pub(super) fn matches(&self) -> &[Span] {
        &self.matches
    }

    pub(super) fn take_the_row_before(&mut self, number: u64, row: &KeptRow) {
        if !row.ends_softly {
            self.end_the_line();
        }
        let mut letters = letters_of_the_row(number, row);
        let count = letters.len();
        letters.append(&mut self.front_of_the_line);
        for place in (0..count).rev() {
            let span = letters
                .get(place..)
                .and_then(|letters| self.sought.span_at_the_front_of(letters));
            if let Some(span) = span {
                self.note(Occurrence {
                    letters_to_the_end_of_the_line: self.letters_of_the_line + count - place,
                    span,
                });
            }
        }
        self.letters_of_the_line += count;
        letters.truncate(self.sought.count_of_letters().saturating_sub(1));
        self.front_of_the_line = letters;
    }

    fn note(&mut self, occurrence: Occurrence) {
        let is_apart = self
            .overlapping
            .last()
            .is_some_and(|newer| self.are_apart(occurrence, *newer));
        if is_apart {
            self.choose_from_the_front();
        }
        self.overlapping.push(occurrence);
    }

    fn are_apart(&self, older: Occurrence, newer: Occurrence) -> bool {
        older.letters_to_the_end_of_the_line
            >= newer.letters_to_the_end_of_the_line + self.sought.count_of_letters()
    }

    fn choose_from_the_front(&mut self) {
        let mut chosen: Vec<Occurrence> = Vec::new();
        for occurrence in std::mem::take(&mut self.overlapping).into_iter().rev() {
            let is_apart = chosen
                .last()
                .is_none_or(|older| self.are_apart(*older, occurrence));
            if is_apart {
                chosen.push(occurrence);
            }
        }
        let newest_first = chosen.into_iter().rev();
        self.matches
            .extend(newest_first.map(|occurrence| occurrence.span));
    }

    pub(super) fn end_the_line(&mut self) {
        self.choose_from_the_front();
        self.front_of_the_line.clear();
        self.letters_of_the_line = 0;
    }
}
