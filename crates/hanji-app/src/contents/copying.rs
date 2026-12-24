use std::collections::BTreeMap;

use hanji_protocol::numbers::{Numbering, RequestNumber, TerminalNumber};
use hanji_protocol::screen::History;

use crate::contents::row::KeptRow;
use crate::contents::text::Span;
use crate::contents::{Contents, MOST_ROWS_OF_A_READ, WantedRows};

const MOST_BYTES_OF_A_COPY: usize = 8_000_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Failure {
    TooLarge,
    RowsMissing,
}

impl Failure {
    #[must_use]
    pub fn sentence(self) -> &'static str {
        match self {
            Self::TooLarge => "8MB보다 큰 글은 복사할 수 없어요. 더 짧게 선택해 주세요",
            Self::RowsMissing => "글을 모두 불러오지 못해서 복사하지 못했어요. 다시 복사해 주세요",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CopyStep {
    Reads(WantedRows),
    Waits,
    Copied(String),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Copying {
    pub terminal: TerminalNumber,
    numbering: Numbering,
    span: Span,
    texts: BTreeMap<u64, String>,
    bytes: usize,
    asked: Option<RequestNumber>,
    read_up_to: u64,
}

impl Copying {
    #[must_use]
    pub fn of(span: Span, (terminal, contents): (TerminalNumber, &Contents)) -> Option<Self> {
        let mut copying = Self {
            terminal,
            numbering: contents.numbering()?,
            span,
            texts: BTreeMap::new(),
            bytes: 0,
            asked: None,
            read_up_to: 0,
        };
        for (number, row) in contents.numbered_rows() {
            copying.keep(number, row);
        }
        Some(copying)
    }

    fn keep(&mut self, number: u64, row: &KeptRow) {
        if !self.span.covers_the_row(number) || self.texts.contains_key(&number) {
            return;
        }
        let text = self.span.text_in(number, row);
        self.bytes += text.len();
        self.texts.insert(number, text);
    }

    pub fn note_that_it_asked(&mut self, request: RequestNumber) {
        self.asked = Some(request);
    }

    #[must_use]
    pub fn waits_for(&self, request: RequestNumber) -> bool {
        self.asked == Some(request)
    }

    #[must_use]
    pub fn is_sent_later(&self, is_sent_later: impl Fn(RequestNumber) -> bool) -> bool {
        self.asked.is_some_and(is_sent_later)
    }

    pub fn take(&mut self, history: &History) {
        for (number, row) in (history.number_of_the_first_row..).zip(&history.rows) {
            self.keep(number, &KeptRow::of(row));
        }
        if !history.more_follows {
            self.asked = None;
        }
    }

    fn first_missing(&self) -> Option<u64> {
        let mut expected = self.span.start.row;
        for number in self.texts.keys() {
            if *number != expected {
                break;
            }
            expected += 1;
        }
        (expected <= self.span.end.row).then_some(expected)
    }

    pub fn next_step(&mut self) -> Result<CopyStep, Failure> {
        if self.bytes > MOST_BYTES_OF_A_COPY {
            return Err(Failure::TooLarge);
        }
        if self.asked.is_some() {
            return Ok(CopyStep::Waits);
        }
        let Some(first_row) = self.first_missing() else {
            let texts = std::mem::take(&mut self.texts);
            return Ok(CopyStep::Copied(texts.into_values().collect()));
        };
        if first_row < self.read_up_to {
            return Err(Failure::RowsMissing);
        }
        let end = self
            .texts
            .range(first_row..)
            .next()
            .map_or(self.span.end.row + 1, |(number, _)| *number);
        let count = (end - first_row).min(MOST_ROWS_OF_A_READ);
        self.read_up_to = first_row + count;
        Ok(CopyStep::Reads(WantedRows {
            numbering: self.numbering,
            first_row,
            count: u32::try_from(count).unwrap_or(u32::MAX),
        }))
    }
}
