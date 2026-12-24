use crate::data::Data;
use crate::failure::{Fault, Kind};
use crate::memory::Memory;
use crate::names::Symbol;
use crate::value::{Function, Spot, Value};

pub const DEEPEST_OUTSIDE: usize = 64;

#[derive(Clone, PartialEq, Debug)]
pub struct Copied {
    pub data: Data,
    pub items: usize,
    pub bytes: usize,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Stopped {
    TooLarge,
    TooDeep,
    Dotted,
    Lost(Fault),
}

impl From<Fault> for Stopped {
    fn from(fault: Fault) -> Self {
        Self::Lost(fault)
    }
}

enum Whole {
    List {
        rest: Value,
        items: Vec<Data>,
    },
    Table {
        spot: Spot,
        entries: Vec<(String, Data)>,
    },
}

enum Part {
    Whole(Whole),
    Done(Data),
}

enum Inward {
    Take(Data),
    MakeList(usize),
    MakeTable(Vec<Symbol>),
}

impl Whole {
    fn add(&mut self, data: Data) {
        match self {
            Self::List { items, .. } => items.push(data),
            Self::Table { entries, .. } => {
                if let Some((_, held)) = entries.last_mut() {
                    *held = data;
                }
            }
        }
    }

    fn closed(self) -> Data {
        match self {
            Self::List { items, .. } => Data::List(items),
            Self::Table { entries, .. } => Data::Table(entries),
        }
    }
}

struct Copying {
    most: usize,
    items: usize,
    bytes: usize,
}

impl Copying {
    fn count(&mut self, bytes: usize) -> Result<(), Stopped> {
        self.items += 1;
        self.bytes = self.bytes.saturating_add(bytes);
        if self.bytes > self.most {
            Err(Stopped::TooLarge)
        } else {
            Ok(())
        }
    }
}

impl Memory {
    pub fn copied_out(&self, value: Value, most: usize) -> Result<Copied, Stopped> {
        let mut copying = Copying {
            most,
            items: 0,
            bytes: 0,
        };
        let mut open: Vec<Whole> = Vec::new();
        let mut part = self.part_of(value, &mut copying)?;
        loop {
            match part {
                Part::Whole(whole) => {
                    if open.len() >= DEEPEST_OUTSIDE {
                        return Err(Stopped::TooDeep);
                    }
                    open.push(whole);
                }
                Part::Done(data) => {
                    let Some(whole) = open.last_mut() else {
                        return Ok(Copied {
                            data,
                            items: copying.items,
                            bytes: copying.bytes,
                        });
                    };
                    whole.add(data);
                }
            }
            part = self.next_part(&mut open, &mut copying)?;
        }
    }

    fn next_part(&self, open: &mut Vec<Whole>, copying: &mut Copying) -> Result<Part, Stopped> {
        let Some(mut whole) = open.pop() else {
            return Err(Stopped::Lost(Fault::internal("a list that is copied")));
        };
        let next = self.next_inside(&mut whole)?;
        let Some(value) = next else {
            return Ok(Part::Done(whole.closed()));
        };
        open.push(whole);
        copying.count(size_of::<Data>())?;
        self.part_of(value, copying)
    }

    fn next_inside(&self, whole: &mut Whole) -> Result<Option<Value>, Stopped> {
        match whole {
            Whole::List { rest, .. } => {
                if let Value::Pair(spot) = *rest {
                    let pair = self.pair(spot)?;
                    *rest = pair.rest;
                    Ok(Some(pair.first))
                } else if *rest == Value::Empty {
                    Ok(None)
                } else {
                    Err(Stopped::Dotted)
                }
            }
            Whole::Table { spot, entries } => {
                let Some((name, value)) = self.table(*spot)?.get(entries.len()) else {
                    return Ok(None);
                };
                entries.push((self.word(*name)?.to_owned(), Data::Boolean(false)));
                Ok(Some(*value))
            }
        }
    }

    fn part_of(&self, value: Value, copying: &mut Copying) -> Result<Part, Stopped> {
        let data = match value {
            Value::Empty | Value::Pair(_) => {
                return Ok(Part::Whole(Whole::List {
                    rest: value,
                    items: Vec::new(),
                }));
            }
            Value::Table(spot) => {
                return Ok(Part::Whole(Whole::Table {
                    spot,
                    entries: Vec::new(),
                }));
            }
            Value::Text(spot) => {
                let text = self.text(spot)?;
                copying.count(text.len())?;
                return Ok(Part::Done(Data::Text(text.to_owned())));
            }
            Value::Boolean(boolean) => Data::Boolean(boolean),
            Value::Integer(integer) => Data::Integer(integer),
            Value::Decimal(decimal) => Data::Decimal(decimal),
            Value::Symbol(symbol) => Data::Symbol(self.word(symbol)?.to_owned()),
            Value::Refusal(reason) => Data::Refusal(self.word(reason)?.to_owned()),
            Value::Object(object) => Data::Object(object),
            Value::Closure(_) | Value::Native(_) | Value::Offered(_) => {
                Data::Function(Function(value))
            }
            Value::Failure(spot) => {
                Data::Other(format!("an error of the kind {}", self.raised(spot)?.kind))
            }
        };
        copying.count(data.bytes_without_its_parts())?;
        Ok(Part::Done(data))
    }

    pub fn copied_in(&mut self, data: Data) -> Result<Value, Fault> {
        let mut waiting = vec![Inward::Take(data)];
        let mut made = Vec::new();
        while let Some(next) = waiting.pop() {
            let value = match next {
                Inward::Take(Data::List(items)) => {
                    waiting.push(Inward::MakeList(items.len()));
                    waiting.extend(items.into_iter().rev().map(Inward::Take));
                    continue;
                }
                Inward::Take(Data::Table(entries)) => {
                    let names = entries
                        .iter()
                        .map(|(name, _)| self.symbol(name))
                        .collect::<Result<Vec<_>, _>>()?;
                    waiting.push(Inward::MakeTable(names));
                    waiting.extend(
                        entries
                            .into_iter()
                            .rev()
                            .map(|(_, value)| Inward::Take(value)),
                    );
                    continue;
                }
                Inward::Take(leaf) => self.copied_leaf(leaf)?,
                Inward::MakeList(count) => {
                    let items = made.split_off(made.len().saturating_sub(count));
                    self.list(&items)?
                }
                Inward::MakeTable(names) => {
                    let values = made.split_off(made.len().saturating_sub(names.len()));
                    self.make_table(names.len(), |_| Ok(names.into_iter().zip(values).collect()))?
                }
            };
            self.budget.step(1)?;
            made.push(value);
        }
        made.pop()
            .ok_or_else(|| Fault::internal("a value of the app"))
    }

    fn copied_leaf(&mut self, leaf: Data) -> Result<Value, Fault> {
        Ok(match leaf {
            Data::Boolean(boolean) => Value::Boolean(boolean),
            Data::Integer(integer) => Value::Integer(integer),
            Data::Decimal(decimal) if decimal.is_finite() => Value::Decimal(decimal),
            Data::Decimal(decimal) => {
                return Err(Fault::new(Kind::Number, "the app gave no finite number")
                    .expecting("a finite decimal")
                    .finding(decimal.to_string()));
            }
            Data::Symbol(word) => Value::Symbol(self.symbol(&word)?),
            Data::Refusal(reason) => Value::Refusal(self.symbol(&reason)?),
            Data::Object(object) => Value::Object(object),
            Data::Function(function) if function.outlives_its_evaluation() => function.0,
            Data::Function(_) => return Err(Fault::internal("a function of another evaluation")),
            Data::Text(text) | Data::Other(text) => self.make_text(text.len(), |_| Ok(text))?,
            Data::List(_) | Data::Table(_) => Value::Empty,
        })
    }
}
