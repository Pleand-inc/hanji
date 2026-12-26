use std::ops::Range;

use hanji_configuration::terminal::look::{Attribute, ColorOfACell, Look, Underline};
use hanji_protocol::look as told;
use hanji_protocol::row::{Cell, Row as ToldRow};

use crate::drawing::screen::{Kind, Row};

const ATTRIBUTES: [(told::Attribute, Attribute); 8] = [
    (told::Attribute::Bold, Attribute::Bold),
    (told::Attribute::Faint, Attribute::Faint),
    (told::Attribute::Italic, Attribute::Italic),
    (told::Attribute::Blinking, Attribute::Blinking),
    (told::Attribute::Reversed, Attribute::Reversed),
    (told::Attribute::Hidden, Attribute::Hidden),
    (told::Attribute::StruckOut, Attribute::StruckOut),
    (told::Attribute::Overlined, Attribute::Overlined),
];

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LinkedCells {
    pub columns: Range<u16>,
    pub address: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct KeptRow {
    pub drawn: Row,
    pub links: Vec<LinkedCells>,
    pub ends_softly: bool,
    pub columns: u16,
}

fn color_of(color: told::Color) -> ColorOfACell {
    match color {
        told::Color::Default => ColorOfACell::Default,
        told::Color::OfThePalette(number) => ColorOfACell::OfThePalette(number),
        told::Color::Direct { red, green, blue } => ColorOfACell::Direct { red, green, blue },
    }
}

fn underline_of(underline: told::Underline) -> Underline {
    match underline {
        told::Underline::None => Underline::None,
        told::Underline::Straight => Underline::Straight,
        told::Underline::Double => Underline::Double,
        told::Underline::Curly => Underline::Curly,
        told::Underline::Dotted => Underline::Dotted,
        told::Underline::Dashed => Underline::Dashed,
    }
}

fn look_of(look: told::Look) -> Look {
    let plain = Look {
        underline: underline_of(look.underline),
        text: color_of(look.text),
        background: color_of(look.background),
        color_of_the_underline: color_of(look.color_of_the_underline),
        ..Look::default()
    };
    ATTRIBUTES
        .into_iter()
        .filter(|(told, _)| look.attributes.have(*told))
        .fold(plain, |look, (_, drawn)| look.with(drawn))
}

fn kind_and_letter(cell: Cell) -> (Kind, Option<char>) {
    match cell {
        Cell::Empty => (Kind::Empty, None),
        Cell::OneCell(letter) => (Kind::OneCell, Some(letter)),
        Cell::FirstOfTwo(letter) => (Kind::FirstOfTwo, Some(letter)),
        Cell::SecondOfTwo => (Kind::SecondOfTwo, None),
    }
}

impl KeptRow {
    #[must_use]
    pub fn of(row: &ToldRow) -> Self {
        let mut kept = Self {
            ends_softly: row.ends_softly,
            ..Self::default()
        };
        for stretch in &row.stretches {
            let look = look_of(stretch.style.look);
            let first = kept.columns;
            for cell in &stretch.cells {
                let (kind, letter) = kind_and_letter(*cell);
                let further = row
                    .further_points
                    .iter()
                    .find(|further| further.column == kept.columns)
                    .map_or([].as_slice(), |further| further.points.as_slice());
                let text: String = letter.into_iter().chain(further.iter().copied()).collect();
                kept.drawn.push((kind, look), &text);
                kept.columns = kept.columns.saturating_add(1);
            }
            let address = stretch.style.link.and_then(|link| row.address_of(link));
            if let Some(address) = address {
                kept.links.push(LinkedCells {
                    columns: first..kept.columns,
                    address: address.to_owned(),
                });
            }
        }
        kept
    }

    #[must_use]
    pub fn text_at(&self, column: u16) -> &str {
        self.drawn.cell(column).map_or("", |(_, text)| text)
    }

    #[must_use]
    pub fn is_a_second_half(&self, column: u16) -> bool {
        self.drawn
            .cell(column)
            .is_some_and(|(cell, _)| cell.kind == Kind::SecondOfTwo)
    }

    #[must_use]
    pub fn is_blank_at(&self, column: u16) -> bool {
        !self.is_a_second_half(column) && self.text_at(column).trim().is_empty()
    }

    #[must_use]
    pub fn end_of_the_text(&self) -> u16 {
        (0..self.columns)
            .rev()
            .find(|column| !self.is_blank_at(*column))
            .map_or(0, |column| column + 1)
    }

    #[must_use]
    pub fn end_of_what_the_line_holds(&self) -> u16 {
        if !self.ends_softly {
            return self.columns;
        }
        (0..self.columns)
            .rev()
            .find(|column| self.is_a_second_half(*column) || !self.text_at(*column).is_empty())
            .map_or(0, |column| column + 1)
    }

    #[must_use]
    pub fn text_in(&self, columns: Range<u16>) -> String {
        let end = columns.end.min(self.columns);
        let mut text = String::new();
        for column in columns.start..end {
            if self.is_a_second_half(column) {
                continue;
            }
            let letter = self.text_at(column);
            text.push_str(if letter.is_empty() { " " } else { letter });
        }
        if end < self.end_of_the_text() {
            return text;
        }
        let cells_that_nobody_wrote = (columns.start..end)
            .rev()
            .take_while(|column| self.text_at(*column).is_empty())
            .count();
        let blanks = if self.ends_softly {
            cells_that_nobody_wrote
        } else {
            text.len()
        };
        let written = text.trim_end_matches(' ').len();
        text.truncate(written.max(text.len().saturating_sub(blanks)));
        text
    }

    #[must_use]
    pub fn address_at(&self, column: u16) -> Option<&LinkedCells> {
        self.links
            .iter()
            .find(|link| link.columns.contains(&column))
    }
}
