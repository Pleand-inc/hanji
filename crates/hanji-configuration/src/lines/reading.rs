use hanji_lisp::{Kind, Place};

use crate::complaint::Complaint;
use crate::lines::left_out::LeftOut;

const BYTE_ORDER_MARK: char = '\u{feff}';
const NOTE: char = '#';
const QUOTE: char = '"';
const ESCAPE: char = '\\';

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Word {
    pub text: String,
    pub is_quoted: bool,
    pub place: Place,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Line {
    pub first: Word,
    pub rest: Vec<Word>,
}

struct Row {
    file: String,
    number: u32,
    letters: Vec<char>,
}

fn separates(letter: char) -> bool {
    letter == ' ' || letter == '\t'
}

fn counted_from_one(index: usize) -> u32 {
    u32::try_from(index).map_or(u32::MAX, |index| index.saturating_add(1))
}

impl Row {
    fn place(&self, from: usize, to: usize) -> Place {
        Place {
            file: self.file.clone(),
            line: self.number,
            column: counted_from_one(from),
            end_line: self.number,
            end_column: counted_from_one(to),
        }
    }

    fn letter(&self, at: usize) -> Option<char> {
        self.letters.get(at).copied()
    }

    fn start_of_a_word_from(&self, from: usize) -> Option<usize> {
        let mut rest = self.letters.iter().enumerate().skip(from);
        rest.find(|(_, letter)| !separates(**letter))
            .map(|(at, _)| at)
    }

    fn unquoted_word_at(&self, from: usize) -> Result<(Word, usize), Box<LeftOut>> {
        let mut to = from;
        let mut text = String::new();
        while let Some(letter) = self.letter(to).filter(|letter| !separates(*letter)) {
            if letter == QUOTE {
                return Err(LeftOut::at(
                    &self.place(to, to + 1),
                    Complaint::new(Kind::Read, "a `\"` stands inside a word")
                        .expecting("a `\"` at the start of the word")
                        .finding(format!("a `\"` after `{text}`")),
                ));
            }
            text.push(letter);
            to += 1;
        }
        let word = Word {
            text,
            is_quoted: false,
            place: self.place(from, to),
        };
        Ok((word, to))
    }

    fn quoted_word_at(&self, from: usize) -> Result<(Word, usize), Box<LeftOut>> {
        let mut text = String::new();
        let mut at = from + 1;
        while let Some(letter) = self.letter(at) {
            match (letter, self.letter(at + 1)) {
                (QUOTE, after) => {
                    let to = at + 1;
                    if let Some(other) = after.filter(|after| !separates(*after)) {
                        return Err(LeftOut::at(
                            &self.place(to, to + 1),
                            Complaint::new(Kind::Read, "a character stands after a closing `\"`")
                                .expecting("a space, a tab or the end of the line")
                                .finding(format!("`{other}`")),
                        ));
                    }
                    let word = Word {
                        text,
                        is_quoted: true,
                        place: self.place(from, to),
                    };
                    return Ok((word, to));
                }
                (ESCAPE, Some(escaped)) if escaped == QUOTE || escaped == ESCAPE => {
                    text.push(escaped);
                    at += 2;
                }
                (ESCAPE, Some(other)) => {
                    return Err(LeftOut::at(
                        &self.place(at, at + 2),
                        Complaint::new(Kind::Read, "a `\\` inside quotes stands for no character")
                            .expecting("`\\\"` for a `\"`, or `\\\\` for a `\\`")
                            .finding(format!("`\\{other}`")),
                    ));
                }
                (other, _) => {
                    text.push(other);
                    at += 1;
                }
            }
        }
        Err(LeftOut::at(
            &self.place(from, from + 1),
            Complaint::new(Kind::Read, "the quotes are not closed")
                .expecting("a `\"` at the end of the text")
                .finding("the end of the line"),
        ))
    }

    fn words(&self) -> Result<Vec<Word>, Box<LeftOut>> {
        let mut words = Vec::new();
        let mut end = 0;
        while let Some(start) = self.start_of_a_word_from(end) {
            let first_letter = self.letter(start);
            if first_letter == Some(NOTE) && words.is_empty() {
                return Ok(words);
            }
            let (word, to) = if first_letter == Some(QUOTE) {
                self.quoted_word_at(start)?
            } else {
                self.unquoted_word_at(start)?
            };
            words.push(word);
            end = to;
        }
        Ok(words)
    }

    fn line(&self) -> Option<Result<Line, Box<LeftOut>>> {
        match self.words() {
            Ok(words) => {
                let mut words = words.into_iter();
                let first = words.next()?;
                let rest = words.collect();
                Some(Ok(Line { first, rest }))
            }
            Err(left_out) => Some(Err(left_out)),
        }
    }
}

#[must_use]
pub fn lines_in(file: &str, text: &str) -> Vec<Result<Line, Box<LeftOut>>> {
    let text = text.strip_prefix(BYTE_ORDER_MARK).unwrap_or(text);
    let rows = text.split('\n').enumerate().map(|(index, row)| Row {
        file: file.to_owned(),
        number: counted_from_one(index),
        letters: row.strip_suffix('\r').unwrap_or(row).chars().collect(),
    });
    rows.filter_map(|row| row.line()).collect()
}
