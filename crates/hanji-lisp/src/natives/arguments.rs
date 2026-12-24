use crate::failure::{Fault, Kind};
use crate::memory::Memory;
use crate::names::{Symbol, is_a_property};
use crate::number::Number;
use crate::value::{Spot, Value};

const ORDINALS: [&str; 8] = [
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth",
];

pub fn argument_at(place: usize) -> String {
    ORDINALS.get(place).map_or_else(
        || format!("argument {}", place + 1),
        |ordinal| format!("the {ordinal} argument"),
    )
}

pub fn out_of_range(place: usize, expected: &str, found: impl Into<String>) -> Fault {
    Fault::new(
        Kind::Value,
        format!("{} is out of range", argument_at(place)),
    )
    .expecting(expected)
    .finding(found)
}

pub fn value_at(arguments: &[Value], place: usize) -> Result<Value, Fault> {
    arguments
        .get(place)
        .copied()
        .ok_or_else(|| Fault::internal("an argument"))
}

pub fn number_of(value: Value) -> Option<Number> {
    if let Value::Integer(integer) = value {
        Some(Number::Integer(integer))
    } else if let Value::Decimal(decimal) = value {
        Some(Number::Decimal(decimal))
    } else {
        None
    }
}

impl Memory {
    pub fn wrong_type(&self, place: usize, wrong: (&str, Value)) -> Fault {
        let (expected, value) = wrong;
        match self.described(value) {
            Ok(found) => Fault::new(
                Kind::Type,
                format!("{} has another kind than expected", argument_at(place)),
            )
            .expecting(expected)
            .finding(found),
            Err(fault) => fault,
        }
    }

    pub fn number_at(&self, arguments: &[Value], place: usize) -> Result<Number, Fault> {
        let value = value_at(arguments, place)?;
        number_of(value).ok_or_else(|| self.wrong_type(place, ("a number", value)))
    }

    pub fn integer_at(&self, arguments: &[Value], place: usize) -> Result<i64, Fault> {
        let value = value_at(arguments, place)?;
        if let Value::Integer(integer) = value {
            Ok(integer)
        } else {
            Err(self.wrong_type(place, ("an integer", value)))
        }
    }

    pub fn text_at(&self, arguments: &[Value], place: usize) -> Result<Spot, Fault> {
        let value = value_at(arguments, place)?;
        if let Value::Text(spot) = value {
            Ok(spot)
        } else {
            Err(self.wrong_type(place, ("a string", value)))
        }
    }

    pub fn table_at(&self, arguments: &[Value], place: usize) -> Result<Spot, Fault> {
        let value = value_at(arguments, place)?;
        if let Value::Table(spot) = value {
            Ok(spot)
        } else {
            Err(self.wrong_type(place, ("a table", value)))
        }
    }

    pub fn property_at(&self, arguments: &[Value], place: usize) -> Result<Symbol, Fault> {
        let value = value_at(arguments, place)?;
        if let Value::Symbol(symbol) = value
            && is_a_property(self.word(symbol)?)
        {
            Ok(symbol)
        } else {
            Err(self.wrong_type(place, ("a symbol with a colon, such as :name", value)))
        }
    }

    pub fn list_at(&mut self, arguments: &[Value], place: usize) -> Result<Vec<Value>, Fault> {
        let value = value_at(arguments, place)?;
        let mut items = Vec::new();
        let mut rest = value;
        while let Value::Pair(spot) = rest {
            self.budget.step(1)?;
            let pair = self.pair(spot)?;
            items.push(pair.first);
            rest = pair.rest;
        }
        if rest == Value::Empty {
            Ok(items)
        } else {
            Err(self.wrong_type(place, ("a list", value)))
        }
    }
}
