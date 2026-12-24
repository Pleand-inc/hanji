use std::cmp::Ordering;

use crate::failure::{Fault, Kind};
use crate::memory::Memory;
use crate::natives::Textual;
use crate::natives::arguments::{out_of_range, value_at};
use crate::value::{Spot, Value};

const SPACES_AT_THE_ENDS: [char; 4] = [' ', '\t', '\n', '\r'];

const CAPITAL_SIGMA: char = 'Σ';
const SMALL_SIGMA_INSIDE_A_WORD: char = 'σ';

fn bytes_after<Changed: Iterator<Item = char>>(text: &str, change: fn(char) -> Changed) -> usize {
    if text.is_ascii() {
        return text.len();
    }
    text.chars()
        .map(|character| {
            if character.is_ascii() {
                1
            } else {
                change(character).map(char::len_utf8).sum()
            }
        })
        .sum()
}

fn lower_case_with_one_small_sigma(text: &str, bytes: usize) -> String {
    let mut lowered = String::with_capacity(bytes);
    for (index, part) in text.split(CAPITAL_SIGMA).enumerate() {
        if index > 0 {
            lowered.push(SMALL_SIGMA_INSIDE_A_WORD);
        }
        lowered.push_str(&part.to_lowercase());
    }
    lowered
}

fn offset_of(text: &str, place: usize) -> Option<usize> {
    text.char_indices()
        .map(|(offset, _)| offset)
        .chain([text.len()])
        .nth(place)
}

fn place_in(text: &str, part: &str) -> Option<usize> {
    let offset = text.find(part)?;
    text.get(..offset).map(|before| before.chars().count())
}

fn integer_from(count: usize) -> Result<Value, Fault> {
    i64::try_from(count).map_or_else(
        |cause| Err(Fault::internal(&format!("a count ({cause})"))),
        |integer| Ok(Value::Integer(integer)),
    )
}

impl Memory {
    pub fn call_textual(&mut self, textual: Textual, arguments: &[Value]) -> Result<Value, Fault> {
        match textual {
            Textual::IsText => Ok(Value::Boolean(matches!(
                value_at(arguments, 0)?,
                Value::Text(_)
            ))),
            Textual::Length => {
                let spot = self.read_text_at(arguments, 0)?;
                integer_from(self.text(spot)?.chars().count())
            }
            Textual::Substring => self.substring(arguments),
            Textual::Append => {
                let texts = (0..arguments.len())
                    .map(|place| self.text_at(arguments, place))
                    .collect::<Result<Vec<_>, _>>()?;
                self.budget.step(texts.len())?;
                self.joined(&texts, "")
            }
            Textual::Equal => self.ordered_texts(arguments, Ordering::is_eq),
            Textual::Less => self.ordered_texts(arguments, Ordering::is_lt),
            Textual::Upcase => {
                let spot = self.read_text_at(arguments, 0)?;
                let bytes = bytes_after(self.text(spot)?, char::to_uppercase);
                self.make_text(bytes, |memory| Ok(memory.text(spot)?.to_uppercase()))
            }
            Textual::Downcase => {
                let spot = self.read_text_at(arguments, 0)?;
                let bytes = bytes_after(self.text(spot)?, char::to_lowercase);
                self.make_text(bytes, |memory| {
                    Ok(lower_case_with_one_small_sigma(memory.text(spot)?, bytes))
                })
            }
            Textual::Contains => {
                let text = self.read_text_at(arguments, 0)?;
                let part = self.read_text_at(arguments, 1)?;
                place_in(self.text(text)?, self.text(part)?)
                    .map_or(Ok(Value::Boolean(false)), integer_from)
            }
            Textual::Prefix => self.part_at_an_end(arguments, |text, part| text.starts_with(part)),
            Textual::Suffix => self.part_at_an_end(arguments, |text, part| text.ends_with(part)),
            Textual::Join => self.join(arguments),
            Textual::Split => self.split(arguments),
            Textual::Trim => {
                let spot = self.read_text_at(arguments, 0)?;
                let bytes = self.text(spot)?.trim_matches(SPACES_AT_THE_ENDS).len();
                self.make_text(bytes, |memory| {
                    Ok(memory
                        .text(spot)?
                        .trim_matches(SPACES_AT_THE_ENDS)
                        .to_owned())
                })
            }
            Textual::IsSymbol => Ok(Value::Boolean(matches!(
                value_at(arguments, 0)?,
                Value::Symbol(_)
            ))),
            Textual::OfASymbol => {
                let value = value_at(arguments, 0)?;
                let Value::Symbol(symbol) = value else {
                    return Err(self.wrong_type(0, ("a symbol", value)));
                };
                let bytes = self.word(symbol)?.len();
                self.make_text(bytes, |memory| Ok(memory.word(symbol)?.to_owned()))
            }
        }
    }

    fn read_text_at(&mut self, arguments: &[Value], place: usize) -> Result<Spot, Fault> {
        let spot = self.text_at(arguments, place)?;
        let bytes = self.text(spot)?.len();
        self.budget.step_for_text(bytes)?;
        Ok(spot)
    }

    fn joined(&mut self, texts: &[Spot], separator: &str) -> Result<Value, Fault> {
        let mut bytes = separator
            .len()
            .saturating_mul(texts.len().saturating_sub(1));
        for spot in texts {
            bytes = bytes.saturating_add(self.text(*spot)?.len());
        }
        self.make_text(bytes, |memory| {
            let mut joined = String::with_capacity(bytes);
            for (index, spot) in texts.iter().enumerate() {
                if index > 0 {
                    joined.push_str(separator);
                }
                joined.push_str(memory.text(*spot)?);
            }
            Ok(joined)
        })
    }

    fn substring(&mut self, arguments: &[Value]) -> Result<Value, Fault> {
        let spot = self.read_text_at(arguments, 0)?;
        let start = self.integer_at(arguments, 1)?;
        let end = self.integer_at(arguments, 2)?;
        let text = self.text(spot)?;
        let last = text.chars().count();
        let offset = |place: i64| {
            usize::try_from(place)
                .ok()
                .and_then(|place| offset_of(text, place))
        };
        let Some(from) = offset(start) else {
            return Err(out_of_range(
                1,
                &format!("a place from 0 to {last}"),
                start.to_string(),
            ));
        };
        let Some(to) = offset(end).filter(|to| *to >= from) else {
            return Err(out_of_range(
                2,
                &format!("a place from {start} to {last}"),
                end.to_string(),
            ));
        };
        self.make_text(to - from, |memory| {
            memory
                .text(spot)?
                .get(from..to)
                .map(str::to_owned)
                .ok_or_else(|| Fault::internal("a part of a string"))
        })
    }

    fn ordered_texts(
        &mut self,
        arguments: &[Value],
        is_in_order: fn(Ordering) -> bool,
    ) -> Result<Value, Fault> {
        let mut before = self.read_text_at(arguments, 0)?;
        let mut all_are = true;
        for place in 1..arguments.len() {
            let next = self.read_text_at(arguments, place)?;
            all_are &= is_in_order(self.text(before)?.cmp(self.text(next)?));
            before = next;
        }
        Ok(Value::Boolean(all_are))
    }

    fn part_at_an_end(
        &mut self,
        arguments: &[Value],
        holds: fn(&str, &str) -> bool,
    ) -> Result<Value, Fault> {
        let part = self.read_text_at(arguments, 0)?;
        let text = self.text_at(arguments, 1)?;
        Ok(Value::Boolean(holds(self.text(text)?, self.text(part)?)))
    }

    fn join(&mut self, arguments: &[Value]) -> Result<Value, Fault> {
        let items = self.list_at(arguments, 0)?;
        let separator = self.read_text_at(arguments, 1)?;
        let separator = self.text(separator)?.to_owned();
        let mut texts = Vec::new();
        for item in items {
            let Value::Text(spot) = item else {
                return Err(self.wrong_type(0, ("a list of strings", value_at(arguments, 0)?)));
            };
            texts.push(spot);
        }
        self.joined(&texts, &separator)
    }

    fn split(&mut self, arguments: &[Value]) -> Result<Value, Fault> {
        let spot = self.read_text_at(arguments, 0)?;
        let separator = self.read_text_at(arguments, 1)?;
        let separator = self.text(separator)?.to_owned();
        if separator.is_empty() {
            return Err(Fault::new(Kind::Value, "the separator is empty")
                .expecting("a separator of at least one character")
                .finding("the string \"\""));
        }
        let mut parts = Vec::new();
        let mut from = Some(0);
        while let Some(start) = from {
            self.budget.step(1)?;
            let rest = self.text(spot)?.get(start..).unwrap_or_default();
            let length = rest.find(&separator);
            let end = start + length.unwrap_or(rest.len());
            parts.push(self.make_text(end - start, |memory| {
                Ok(memory
                    .text(spot)?
                    .get(start..end)
                    .unwrap_or_default()
                    .to_owned())
            })?);
            from = length.map(|_| end + separator.len());
        }
        self.list(&parts)
    }
}
