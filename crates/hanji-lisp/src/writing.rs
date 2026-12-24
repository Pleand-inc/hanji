use crate::failure::Fault;
use crate::memory::Memory;
use crate::number::Number;
use crate::value::Value;

const BYTES_IN_A_DESCRIPTION: usize = 60;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bounds {
    pub bytes: usize,
    pub nesting: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Passed {
    Bytes,
    Nesting,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Written {
    pub text: String,
    pub passed: Option<Passed>,
}

enum Piece {
    Value { value: Value, nesting: usize },
    Rest { rest: Value, nesting: usize },
    Word(String),
}

struct Writer {
    bounds: Bounds,
    pieces: Vec<Piece>,
    written: Written,
}

impl Writer {
    fn new(value: Value, bounds: Bounds) -> Self {
        Self {
            bounds,
            pieces: vec![Piece::Value { value, nesting: 0 }],
            written: Written {
                text: String::new(),
                passed: None,
            },
        }
    }

    fn push(&mut self, text: &str) {
        for character in text.chars() {
            if self.written.text.len() + character.len_utf8() > self.bounds.bytes {
                self.written.passed = Some(Passed::Bytes);
                return;
            }
            self.written.text.push(character);
        }
    }

    fn push_escaped(&mut self, text: &str) {
        self.push("\"");
        for character in text.chars() {
            if self.written.passed.is_some() {
                return;
            }
            match character {
                '"' => self.push("\\\""),
                '\\' => self.push("\\\\"),
                '\n' => self.push("\\n"),
                '\t' => self.push("\\t"),
                other => self.push(other.encode_utf8(&mut [0; 4])),
            }
        }
        self.push("\"");
    }

    fn nest(&mut self, nesting: usize) -> usize {
        if nesting >= self.bounds.nesting {
            self.written.passed = Some(Passed::Nesting);
        }
        nesting + 1
    }
}

impl Memory {
    pub fn written(&self, value: Value, bounds: Bounds) -> Result<Written, Fault> {
        let mut writer = Writer::new(value, bounds);
        while writer.written.passed.is_none() {
            let Some(piece) = writer.pieces.pop() else {
                break;
            };
            match piece {
                Piece::Word(word) => writer.push(&word),
                Piece::Rest { rest, nesting } => {
                    self.write_the_rest(&mut writer, (rest, nesting))?;
                }
                Piece::Value { value, nesting } => {
                    if !self.write_a_whole(&mut writer, (value, nesting))? {
                        writer.push(&self.atom(value)?);
                    }
                }
            }
        }
        Ok(writer.written)
    }

    fn write_the_rest(
        &self,
        writer: &mut Writer,
        (rest, nesting): (Value, usize),
    ) -> Result<(), Fault> {
        if rest == Value::Empty {
            writer.push(")");
        } else if let Value::Pair(spot) = rest {
            let pair = self.pair(spot)?;
            writer.push(" ");
            writer.pieces.push(Piece::Rest {
                rest: pair.rest,
                nesting,
            });
            writer.pieces.push(Piece::Value {
                value: pair.first,
                nesting,
            });
        } else {
            writer.push(" . ");
            writer.pieces.push(Piece::Word(")".to_owned()));
            writer.pieces.push(Piece::Value {
                value: rest,
                nesting,
            });
        }
        Ok(())
    }

    fn write_a_whole(
        &self,
        writer: &mut Writer,
        (value, nesting): (Value, usize),
    ) -> Result<bool, Fault> {
        if value == Value::Empty {
            writer.nest(nesting);
            writer.push("()");
            Ok(true)
        } else if let Value::Pair(spot) = value {
            let pair = self.pair(spot)?;
            let nesting = writer.nest(nesting);
            writer.push("(");
            writer.pieces.push(Piece::Rest {
                rest: pair.rest,
                nesting,
            });
            writer.pieces.push(Piece::Value {
                value: pair.first,
                nesting,
            });
            Ok(true)
        } else if let Value::Table(spot) = value {
            let nesting = writer.nest(nesting);
            writer.push("(table");
            writer.pieces.push(Piece::Word(")".to_owned()));
            for (name, value) in self.table(spot)?.iter().rev() {
                writer.pieces.push(Piece::Value {
                    value: *value,
                    nesting,
                });
                writer
                    .pieces
                    .push(Piece::Word(format!(" {} ", self.word(*name)?)));
            }
            Ok(true)
        } else if let Value::Text(spot) = value {
            writer.push_escaped(self.text(spot)?);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn atom(&self, value: Value) -> Result<String, Fault> {
        Ok(match value {
            Value::Boolean(true) => "#t".to_owned(),
            Value::Boolean(false) => "#f".to_owned(),
            Value::Integer(integer) => Number::Integer(integer).written(),
            Value::Decimal(decimal) => Number::Decimal(decimal).written(),
            Value::Symbol(symbol) => self.word(symbol)?.to_owned(),
            Value::Native(index) => self.language.name_of_a_native(index),
            Value::Offered(index) => self.language.name_of_an_offer(index),
            Value::Closure(_) => "a function".to_owned(),
            Value::Failure(spot) => format!("an error of the kind {}", self.raised(spot)?.kind),
            Value::Refusal(reason) => {
                format!("a refusal with the reason {}", self.word(reason)?)
            }
            Value::Object(object) => self.language.name_of_an_object(object.kind),
            Value::Empty | Value::Text(_) | Value::Pair(_) | Value::Table(_) => String::new(),
        })
    }

    pub fn described(&self, value: Value) -> Result<String, Fault> {
        let bounds = Bounds {
            bytes: BYTES_IN_A_DESCRIPTION,
            nesting: usize::MAX,
        };
        let written = self.written(value, bounds)?;
        let ending = if written.passed.is_some() { "…" } else { "" };
        let text = format!("{}{ending}", written.text);
        Ok(match value {
            Value::Integer(_) => format!("the integer {text}"),
            Value::Decimal(_) => format!("the decimal {text}"),
            Value::Symbol(_) => format!("the symbol {text}"),
            Value::Text(_) => format!("the string {text}"),
            Value::Empty => "the empty list".to_owned(),
            Value::Pair(_) => format!("the list {text}"),
            Value::Table(_) => format!("the table {text}"),
            Value::Native(_) | Value::Offered(_) => format!("the function {text}"),
            Value::Boolean(_)
            | Value::Closure(_)
            | Value::Failure(_)
            | Value::Refusal(_)
            | Value::Object(_) => text,
        })
    }
}
