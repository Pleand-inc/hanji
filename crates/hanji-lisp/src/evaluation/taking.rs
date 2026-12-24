use crate::budget::Budget;
use crate::crossing::{Copied, DEEPEST_OUTSIDE, Stopped};
use crate::data::Data;
use crate::failure::{Fault, grouped};
use crate::memory::Memory;
use crate::natives::arguments::{argument_at, number_of, out_of_range};
use crate::number::Number;
use crate::offer::{Parameter, Takes};
use crate::value::Value;

const KIBIBYTE: usize = 1_024;

pub struct Placed {
    pub parameter: Parameter,
    pub place: usize,
    pub value: Value,
}

impl Placed {
    fn most_bytes_of_its_data(&self) -> Option<usize> {
        if let Takes::Data { most_bytes } = self.parameter.takes {
            Some(most_bytes)
        } else {
            None
        }
    }
}

enum Fit {
    Fits,
    OtherKind,
    OutOfRange,
}

fn fit_of_a_kind(is_of_the_kind: bool) -> Fit {
    if is_of_the_kind {
        Fit::Fits
    } else {
        Fit::OtherKind
    }
}

fn fit_in_a_range(is_in_the_range: bool) -> Fit {
    if is_in_the_range {
        Fit::Fits
    } else {
        Fit::OutOfRange
    }
}

fn size(bytes: usize) -> String {
    if bytes.is_multiple_of(KIBIBYTE) {
        format!("{} KiB", bytes / KIBIBYTE)
    } else {
        format!("{} bytes", grouped(bytes))
    }
}

fn number_written(number: f64) -> String {
    let written = Number::Decimal(number).written();
    written.strip_suffix(".0").unwrap_or(&written).to_owned()
}

fn is_a_text(data: &Data) -> bool {
    matches!(data, Data::Text(_))
}

fn fit_when_copied(takes: &Takes, data: &Data) -> Fit {
    match takes {
        Takes::Data { .. } => fit_in_a_range(data.is_plain()),
        Takes::Texts => {
            fit_of_a_kind(matches!(data, Data::List(items) if items.iter().all(is_a_text)))
        }
        Takes::Anything
        | Takes::Boolean
        | Takes::Integer { .. }
        | Takes::Number { .. }
        | Takes::Text { .. }
        | Takes::Symbol
        | Takes::OneOf(_)
        | Takes::Table
        | Takes::Function
        | Takes::Object(_) => Fit::Fits,
    }
}

impl Memory {
    fn expected_by(&self, parameter: &Parameter) -> String {
        let expected = match &parameter.takes {
            Takes::Anything => "a value".to_owned(),
            Takes::Data { most_bytes } => format!(
                "a boolean, a number, a string, a symbol, or a list or a table of these, of at most {}",
                size(*most_bytes)
            ),
            Takes::Boolean => "#t or #f".to_owned(),
            Takes::Integer { least, most } => format!("an integer from {least} to {most}"),
            Takes::Number { least, most } => format!(
                "a number from {} to {}",
                number_written(*least),
                number_written(*most)
            ),
            Takes::Text { most_bytes } => format!("a string of at most {}", size(*most_bytes)),
            Takes::Texts => "a list of strings".to_owned(),
            Takes::Symbol => "a symbol".to_owned(),
            Takes::OneOf(words) => words.join(" or "),
            Takes::Table => "a table".to_owned(),
            Takes::Function => "a function".to_owned(),
            Takes::Object(kind) => self.language.name_of_an_object(*kind),
        };
        let ending = if parameter.or_false { " or #f" } else { "" };
        format!("{expected}{ending}")
    }

    fn fit_of(&self, takes: &Takes, value: Value) -> Fit {
        match takes {
            Takes::Anything | Takes::Data { .. } => Fit::Fits,
            Takes::Boolean => fit_of_a_kind(matches!(value, Value::Boolean(_))),
            Takes::Symbol => fit_of_a_kind(matches!(value, Value::Symbol(_))),
            Takes::Table => fit_of_a_kind(matches!(value, Value::Table(_))),
            Takes::Texts => fit_of_a_kind(matches!(value, Value::Pair(_) | Value::Empty)),
            Takes::Function => fit_of_a_kind(value.is_a_function()),
            Takes::Object(kind) => {
                fit_of_a_kind(matches!(value, Value::Object(object) if object.kind == *kind))
            }
            Takes::Integer { least, most } => {
                if let Value::Integer(integer) = value {
                    fit_in_a_range((*least..=*most).contains(&integer))
                } else {
                    Fit::OtherKind
                }
            }
            Takes::Number { least, most } => number_of(value)
                .map(Number::as_a_decimal)
                .map_or(Fit::OtherKind, |number| {
                    fit_in_a_range((*least..=*most).contains(&number))
                }),
            Takes::Text { most_bytes } => {
                if let Value::Text(spot) = value {
                    fit_in_a_range(self.text(spot).is_ok_and(|text| text.len() <= *most_bytes))
                } else {
                    Fit::OtherKind
                }
            }
            Takes::OneOf(words) => {
                if let Value::Symbol(symbol) = value {
                    fit_in_a_range(
                        self.word(symbol)
                            .is_ok_and(|held| words.iter().any(|word| word == held)),
                    )
                } else {
                    Fit::OtherKind
                }
            }
        }
    }

    fn check_the_fit(&self, placed: &Placed, fit: &Fit) -> Result<(), Fault> {
        match fit {
            Fit::Fits => Ok(()),
            Fit::OtherKind => {
                let expected = self.expected_by(&placed.parameter);
                Err(self.wrong_type(placed.place, (&expected, placed.value)))
            }
            Fit::OutOfRange => {
                let expected = self.expected_by(&placed.parameter);
                let found = self.found_out_of_range(placed)?;
                Err(out_of_range(placed.place, &expected, found))
            }
        }
    }

    fn found_out_of_range(&self, placed: &Placed) -> Result<String, Fault> {
        if let Takes::Text { .. } = placed.parameter.takes
            && let Value::Text(spot) = placed.value
        {
            Ok(format!("a string of {}", size(self.text(spot)?.len())))
        } else {
            self.described(placed.value)
        }
    }

    fn fault_of_a_stop(&self, placed: &Placed, stopped: Stopped) -> Fault {
        let is_data = placed.most_bytes_of_its_data().is_some();
        let expected = self.expected_by(&placed.parameter);
        match stopped {
            Stopped::TooLarge if is_data => out_of_range(placed.place, &expected, "more"),
            Stopped::TooLarge => self.budget.lacks_memory(),
            Stopped::TooDeep => out_of_range(
                placed.place,
                &format!("a value that nests at most {DEEPEST_OUTSIDE} deep"),
                "a deeper one",
            ),
            Stopped::Dotted if is_data => {
                out_of_range(placed.place, &expected, "a pair that is no list")
            }
            Stopped::Dotted => self.wrong_type(placed.place, (&expected, placed.value)),
            Stopped::Lost(fault) => fault,
        }
    }

    fn refused(&self, placed: &Placed, reason: &str) -> Fault {
        let expected = self.expected_by(&placed.parameter);
        self.wrong_type(placed.place, (&expected, placed.value))
            .saying(format!(
                "{} is a refusal with the reason {reason}",
                argument_at(placed.place)
            ))
    }

    pub fn taken(
        &self,
        placed: &Placed,
        (bytes_left, budget): (usize, &mut Budget),
    ) -> Result<Copied, Fault> {
        let takes = &placed.parameter.takes;
        if placed.parameter.or_false && placed.value == Value::Boolean(false) {
            budget.step(1)?;
            return Ok(Copied {
                data: Data::Boolean(false),
                bytes: 0,
            });
        }
        if let Value::Refusal(reason) = placed.value {
            return Err(self.refused(placed, self.word(reason)?));
        }
        self.check_the_fit(placed, &self.fit_of(takes, placed.value))?;
        let most = placed
            .most_bytes_of_its_data()
            .map_or(bytes_left, |most| most.min(bytes_left));
        let copied = self
            .copied_out(placed.value, (most, budget))
            .map_err(|stopped| self.fault_of_a_stop(placed, stopped))?;
        if let Some(reason) = copied.data.reason_inside() {
            return Err(self.refused(placed, reason));
        }
        self.check_the_fit(placed, &fit_when_copied(takes, &copied.data))?;
        Ok(copied)
    }
}
