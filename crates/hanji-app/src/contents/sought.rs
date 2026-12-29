use hanji_trust::in_composed_form;

use crate::contents::Contents;
use crate::contents::row::KeptRow;
use crate::contents::text::{Position, Span};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct FoldedLetter {
    character: char,
    cells: Span,
    begins_its_cells: bool,
    ends_its_cells: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct Sought {
    letters: Vec<char>,
}

fn folded(text: &str) -> Vec<char> {
    if text.is_ascii() {
        return text.to_ascii_lowercase().chars().collect();
    }
    in_composed_form(text)
        .chars()
        .flat_map(char::to_lowercase)
        .collect()
}

fn letters_of_the_cells(text: &str, cells: Span) -> Vec<FoldedLetter> {
    let letters = folded(if text.is_empty() { " " } else { text });
    let last = letters.len().saturating_sub(1);
    letters
        .into_iter()
        .enumerate()
        .map(|(place, character)| FoldedLetter {
            character,
            cells,
            begins_its_cells: place == 0,
            ends_its_cells: place == last,
        })
        .collect()
}

pub(super) fn letters_of_the_row(number: u64, row: &KeptRow) -> Vec<FoldedLetter> {
    let end = if row.ends_softly {
        row.end_of_what_the_line_holds()
    } else {
        row.end_of_the_text()
    };
    (0..end)
        .filter(|column| !row.is_a_second_half(*column))
        .flat_map(|column| {
            let cells = u16::from(row.drawn.cells_of_the_character_at(column));
            let at = |column| Position {
                row: number,
                column,
            };
            let span = Span {
                start: at(column),
                end: at(column + cells),
            };
            letters_of_the_cells(row.text_at(column), span)
        })
        .collect()
}

impl Sought {
    pub(super) fn of(text: &str) -> Option<Self> {
        let letters = folded(text);
        (!letters.is_empty()).then_some(Self { letters })
    }

    pub(super) fn count_of_letters(&self) -> usize {
        self.letters.len()
    }

    pub(super) fn span_at_the_front_of(&self, letters: &[FoldedLetter]) -> Option<Span> {
        let found = letters.get(..self.letters.len())?;
        let is_the_text = found
            .iter()
            .zip(&self.letters)
            .all(|(letter, sought)| letter.character == *sought);
        let (first, last) = (found.first()?, found.last()?);
        (is_the_text && first.begins_its_cells && last.ends_its_cells).then_some(Span {
            start: first.cells.start,
            end: last.cells.end,
        })
    }

    pub(super) fn stands_at(&self, span: Span, contents: &Contents) -> bool {
        let mut letters = Vec::new();
        for number in span.start.row..=span.end.row {
            let Some(row) = contents.row(number) else {
                return false;
            };
            if number < span.end.row && !row.ends_softly {
                return false;
            }
            letters.extend(letters_of_the_row(number, row));
        }
        letters.retain(|letter| letter.cells.start >= span.start);
        self.span_at_the_front_of(&letters) == Some(span)
    }
}
