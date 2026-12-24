use crate::budget::Budget;
use crate::data::Data;
use crate::failure::{Fault, Kind};
use crate::memory::Memory;
use crate::names::Symbol;
use crate::value::{Function, Spot, Value};

pub const DEEPEST_OUTSIDE: usize = 64;

#[derive(Clone, PartialEq, Debug)]
pub struct Copied {
    pub data: Data,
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
    bytes: usize,
    budget: Budget,
}

impl Copying {
    fn count(&mut self, bytes: usize) -> Result<(), Stopped> {
        self.make_room(bytes)?;
        self.budget.step(1)?;
        Ok(())
    }

    fn text(&mut self, text: &str) -> Result<String, Stopped> {
        self.make_room(text.len())?;
        self.budget.step_for_text(text.len())?;
        Ok(text.to_owned())
    }

    fn make_room(&mut self, bytes: usize) -> Result<(), Stopped> {
        self.bytes = self.bytes.saturating_add(bytes);
        if self.bytes > self.most {
            Err(Stopped::TooLarge)
        } else {
            Ok(())
        }
    }
}

impl Memory {
    pub fn copied_out(
        &self,
        value: Value,
        (most, budget): (usize, &mut Budget),
    ) -> Result<Copied, Stopped> {
        let mut copying = Copying {
            most,
            bytes: 0,
            budget: *budget,
        };
        let data = self.data_of(value, &mut copying);
        *budget = copying.budget;
        Ok(Copied {
            data: data?,
            bytes: copying.bytes,
        })
    }

    fn data_of(&self, value: Value, copying: &mut Copying) -> Result<Data, Stopped> {
        let mut open: Vec<Whole> = Vec::new();
        let mut part = self.part_of(value, copying)?;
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
                        return Ok(data);
                    };
                    whole.add(data);
                }
            }
            part = self.next_part(&mut open, copying)?;
        }
    }

    fn next_part(&self, open: &mut Vec<Whole>, copying: &mut Copying) -> Result<Part, Stopped> {
        let Some(mut whole) = open.pop() else {
            return Err(Stopped::Lost(Fault::internal("a list that is copied")));
        };
        let next = self.next_inside(&mut whole, copying)?;
        let Some(value) = next else {
            return Ok(Part::Done(whole.closed()));
        };
        open.push(whole);
        self.part_of(value, copying)
    }

    fn next_inside(
        &self,
        whole: &mut Whole,
        copying: &mut Copying,
    ) -> Result<Option<Value>, Stopped> {
        match whole {
            Whole::List { rest, .. } => {
                if let Value::Pair(spot) = *rest {
                    copying.count(size_of::<Data>())?;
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
                copying.count(size_of::<Data>())?;
                entries.push((copying.text(self.word(*name)?)?, Data::Boolean(false)));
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
                let text = copying.text(self.text(spot)?)?;
                return Ok(Part::Done(Data::Text(text)));
            }
            Value::Symbol(symbol) => {
                let word = copying.text(self.word(symbol)?)?;
                return Ok(Part::Done(Data::Symbol(word)));
            }
            Value::Refusal(reason) => {
                let word = copying.text(self.word(reason)?)?;
                return Ok(Part::Done(Data::Refusal(word)));
            }
            Value::Boolean(boolean) => Data::Boolean(boolean),
            Value::Integer(integer) => Data::Integer(integer),
            Value::Decimal(decimal) => Data::Decimal(decimal),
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
        self.budget.step(1)?;
        let mut waiting = vec![Inward::Take(data)];
        let mut made = Vec::new();
        while let Some(next) = waiting.pop() {
            let value = match next {
                Inward::Take(Data::List(items)) => {
                    self.budget.step(items.len())?;
                    waiting.push(Inward::MakeList(items.len()));
                    waiting.extend(items.into_iter().rev().map(Inward::Take));
                    continue;
                }
                Inward::Take(Data::Table(entries)) => {
                    self.budget.step(entries.len())?;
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
