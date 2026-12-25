use std::collections::BTreeMap;

use hanji_protocol::numbers::{Numbering, RequestNumber, SequenceNumber};
use hanji_protocol::screen::History;

use crate::contents::row::KeptRow;
use crate::contents::scan::ScanFromTheNewest;
use crate::contents::sought::Sought;
use crate::contents::text::Span;
use crate::contents::{Contents, MOST_ROWS_OF_A_READ, NumberedRows, WantedRows};

const MOST_MATCHES: usize = 10_000;

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct Matches {
    pub(super) rows: NumberedRows,
    pub(super) as_of: SequenceNumber,
    pub(super) newest_first: Vec<Span>,
    pub(super) has_more: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct Search {
    rows: NumberedRows,
    as_of: SequenceNumber,
    scan: ScanFromTheNewest,
    first_searched_row: u64,
    oldest_row: u64,
    asked: Option<RequestNumber>,
    came: BTreeMap<u64, KeptRow>,
}

impl Search {
    pub(super) fn begin(sought: Sought, contents: &Contents) -> Option<Self> {
        let mut scan = ScanFromTheNewest::of(sought);
        let first = contents.number_of_the_first_row();
        let screen: Vec<(u64, &KeptRow)> = contents.rows_of_the_screen().collect();
        for (number, row) in screen.into_iter().rev() {
            scan.take_the_row_before(number, row);
        }
        Some(Self {
            rows: contents.numbered_as()?,
            as_of: contents.since()?,
            scan,
            first_searched_row: first,
            oldest_row: contents.number_of_the_oldest_row.min(first),
            asked: None,
            came: BTreeMap::new(),
        })
    }

    pub(super) fn is_of(&self, contents: &Contents) -> bool {
        contents.numbered_as() == Some(self.rows)
    }

    pub(super) fn is_over(&self) -> bool {
        self.first_searched_row <= self.oldest_row || self.scan.matches().len() > MOST_MATCHES
    }

    fn first_row_of_the_piece(&self) -> u64 {
        let first = self.first_searched_row.saturating_sub(MOST_ROWS_OF_A_READ);
        first.max(self.oldest_row).min(self.first_searched_row)
    }

    pub(super) fn wanted_rows(&self) -> Option<WantedRows> {
        if self.asked.is_some() {
            return None;
        }
        let first_row = self.first_row_of_the_piece();
        Some(WantedRows {
            numbering: self.numbering(),
            first_row,
            count: u32::try_from(self.first_searched_row - first_row).ok()?,
        })
    }

    fn numbering(&self) -> Numbering {
        self.rows.numbering
    }

    pub(super) fn note_that_it_asked(&mut self, request: RequestNumber) {
        self.asked = Some(request);
    }

    pub(super) fn waits_for(&self, request: RequestNumber) -> bool {
        self.asked == Some(request)
    }

    pub(super) fn keep_what_is_sent_later(
        &mut self,
        is_sent_later: impl Fn(RequestNumber) -> bool,
    ) {
        self.asked = self.asked.filter(|request| is_sent_later(*request));
        self.came.clear();
    }

    pub(super) fn count_of_rows(&self) -> usize {
        self.came.len()
    }

    pub(super) fn take(&mut self, history: &History) {
        if history.numbering != self.numbering() {
            return;
        }
        self.oldest_row = self.oldest_row.max(history.number_of_the_oldest_row);
        let numbered = (history.number_of_the_first_row..).zip(&history.rows);
        let of_the_piece = numbered
            .filter(|(number, _)| (self.oldest_row..self.first_searched_row).contains(number));
        self.came
            .extend(of_the_piece.map(|(number, row)| (number, KeptRow::of(row))));
        if history.more_follows {
            return;
        }
        let first = self.first_row_of_the_piece();
        let came = std::mem::take(&mut self.came);
        if !(first..self.first_searched_row).all(|number| came.contains_key(&number)) {
            return;
        }
        for (number, row) in came.range(first..).rev() {
            self.scan.take_the_row_before(*number, row);
        }
        self.first_searched_row = first;
        self.asked = None;
    }

    pub(super) fn into_matches(mut self) -> Matches {
        self.scan.end_the_line();
        let found = self.scan.matches();
        Matches {
            rows: self.rows,
            as_of: self.as_of,
            newest_first: found.iter().take(MOST_MATCHES).copied().collect(),
            has_more: found.len() > MOST_MATCHES,
        }
    }
}
