use crate::contents::Contents;
use crate::contents::row::KeptRow;

const MARKS_IN_A_WORD: &str = "_-./~:@";
const BEGINNINGS_OF_AN_ADDRESS: [&str; 2] = ["http://", "https://"];
const MARKS_THAT_END_A_SENTENCE: &str = ".,;:!?";
const BRACKETS: [(char, char); 4] = [('(', ')'), ('[', ']'), ('{', '}'), ('<', '>')];
pub(super) const MOST_BYTES_OF_AN_ADDRESS: usize = 2_083;
const LETTER_THAT_NO_ADDRESS_HOLDS: char = ' ';

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct Position {
    pub row: u64,
    pub column: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Span {
    pub start: Position,
    pub end: Position,
}

impl Span {
    #[must_use]
    pub fn joined_with(self, other: Self) -> Self {
        Self {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }

    #[must_use]
    pub fn holds(self, position: Position) -> bool {
        self.start <= position && position < self.end
    }

    #[must_use]
    pub fn covers_the_row(self, row: u64) -> bool {
        self.start.row <= row && row <= self.end.row
    }

    #[must_use]
    pub fn text_in(self, number: u64, row: &KeptRow) -> String {
        let start = if number == self.start.row {
            self.start.column
        } else {
            0
        };
        if number == self.end.row {
            return row.text_in(start..self.end.column);
        }
        let mut text = row.text_in(start..u16::MAX);
        if !row.ends_softly {
            text.push('\n');
        }
        text
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Link {
    pub span: Span,
    pub address: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Letter {
    first: char,
    only: Option<char>,
    pub(super) span: Span,
}

impl Letter {
    pub(super) fn is_in_a_word(self) -> bool {
        self.first.is_alphanumeric() || MARKS_IN_A_WORD.contains(self.first)
    }

    pub(super) fn may_be_in_an_address(self) -> bool {
        self.only.is_some_and(|letter| letter.is_ascii_graphic())
    }
}

fn length_of_the_address_in(letters: &[Letter]) -> usize {
    let mut address: Vec<char> = letters
        .iter()
        .map_while(|letter| letter.only)
        .take_while(char::is_ascii_graphic)
        .collect();
    while let Some(last) = address.last().copied() {
        let is_a_bracket_without_its_opening = BRACKETS.iter().any(|(opening, closing)| {
            let count = |sign: char| address.iter().filter(|held| **held == sign).count();
            last == *closing && count(*closing) > count(*opening)
        });
        if !is_a_bracket_without_its_opening && !MARKS_THAT_END_A_SENTENCE.contains(last) {
            break;
        }
        address.pop();
    }
    address.len()
}

fn begins_an_address(letters: &[Letter]) -> bool {
    BEGINNINGS_OF_AN_ADDRESS.iter().any(|beginning| {
        letters.len() > beginning.len()
            && letters
                .iter()
                .zip(beginning.chars())
                .all(|(letter, expected)| letter.only == Some(expected))
    })
}

impl Contents {
    #[must_use]
    pub fn character_at(&self, position: Position) -> Span {
        let Some(row) = self.row(position.row) else {
            return Span {
                start: position,
                end: Position {
                    column: position.column + 1,
                    ..position
                },
            };
        };
        let first = row.drawn.first_column_of_the_character_at(position.column);
        let cells = u16::from(row.drawn.cells_of_the_character_at(position.column));
        Span {
            start: Position {
                column: first,
                ..position
            },
            end: Position {
                column: first + cells,
                ..position
            },
        }
    }

    #[must_use]
    pub fn line_around(&self, position: Position) -> Option<Span> {
        self.row(position.row)?;
        let mut first = position.row;
        while let Some(before) = first.checked_sub(1)
            && self.row(before).is_some_and(|row| row.ends_softly)
        {
            first = before;
        }
        let mut last = position.row;
        while self.row(last).is_some_and(|row| row.ends_softly) && self.row(last + 1).is_some() {
            last += 1;
        }
        Some(Span {
            start: Position {
                row: first,
                column: 0,
            },
            end: Position {
                row: last,
                column: self.row(last).map_or(0, |row| row.columns),
            },
        })
    }

    fn letters_of_the_line_around(&self, position: Position) -> Vec<Letter> {
        let Some(line) = self.line_around(position) else {
            return Vec::new();
        };
        (line.start.row..=line.end.row)
            .flat_map(|number| self.letters_of_the_row(number))
            .collect()
    }

    pub(super) fn letters_of_the_row(&self, number: u64) -> Vec<Letter> {
        let Some(row) = self.row(number) else {
            return Vec::new();
        };
        let letter_at = |column| {
            let mut points = row.text_at(column).chars();
            let first = points.next();
            let is_alone = points.next().is_none();
            Letter {
                first: first.unwrap_or(LETTER_THAT_NO_ADDRESS_HOLDS),
                only: first.filter(|_| is_alone),
                span: self.character_at(Position {
                    row: number,
                    column,
                }),
            }
        };
        (0..row.end_of_what_the_line_holds())
            .filter(|column| !row.is_a_second_half(*column))
            .map(letter_at)
            .collect()
    }

    #[must_use]
    pub fn word_around(&self, position: Position) -> Option<Span> {
        let letters = self.letters_of_the_line_around(position);
        letters
            .split(|letter| !letter.is_in_a_word())
            .filter_map(|word| {
                Some(Span {
                    start: word.first()?.span.start,
                    end: word.last()?.span.end,
                })
            })
            .find(|word| word.holds(position))
    }

    #[must_use]
    pub fn link_at(&self, position: Position) -> Option<Link> {
        let linked = self
            .row(position.row)
            .and_then(|row| row.address_at(position.column));
        if let Some(linked) = linked {
            let at = |column| Position { column, ..position };
            return Some(Link {
                span: Span {
                    start: at(linked.columns.start),
                    end: at(linked.columns.end),
                },
                address: linked.address.clone(),
            });
        }
        self.plain_link_at(position)
    }

    fn plain_link_at(&self, position: Position) -> Option<Link> {
        let letters = self.letters_of_the_line_around(position);
        let mut left = letters.as_slice();
        while let Some((_, after)) = left.split_first() {
            if !begins_an_address(left) {
                left = after;
                continue;
            }
            let (address, rest) = left.split_at(length_of_the_address_in(left).max(1));
            let span = Span {
                start: address.first()?.span.start,
                end: address.last()?.span.end,
            };
            if span.holds(position) {
                return (address.len() <= MOST_BYTES_OF_AN_ADDRESS).then(|| Link {
                    span,
                    address: address.iter().map(|letter| letter.first).collect(),
                });
            }
            left = rest;
        }
        None
    }
}
