use crate::failure::Fault;
use crate::memory::Memory;
use crate::natives::Listing;
use crate::natives::arguments::{out_of_range, value_at};
use crate::number::Number;
use crate::value::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Part {
    First,
    Rest,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Match {
    Same,
    Equal,
}

impl Memory {
    pub fn call_listing(&mut self, listing: Listing, arguments: &[Value]) -> Result<Value, Fault> {
        match listing {
            Listing::Cons => self.cons(value_at(arguments, 0)?, value_at(arguments, 1)?),
            Listing::Car => self.part_at(arguments, &[Part::First]),
            Listing::Cdr => self.part_at(arguments, &[Part::Rest]),
            Listing::Cadr => self.part_at(arguments, &[Part::Rest, Part::First]),
            Listing::Cddr => self.part_at(arguments, &[Part::Rest, Part::Rest]),
            Listing::Caddr => self.part_at(arguments, &[Part::Rest, Part::Rest, Part::First]),
            Listing::List => {
                self.budget.step(arguments.len())?;
                self.list(arguments)
            }
            Listing::Append => self.append(arguments),
            Listing::Reverse => {
                let mut items = self.list_at(arguments, 0)?;
                items.reverse();
                self.list(&items)
            }
            Listing::Length => self.length(arguments),
            Listing::ListRef => {
                let rest = self.tail(arguments)?;
                if let Value::Pair(spot) = rest {
                    Ok(self.pair(spot)?.first)
                } else {
                    Err(self.past_the_end(arguments)?)
                }
            }
            Listing::ListTail => self.tail(arguments),
            Listing::Memq => self.member(arguments, Match::Same),
            Listing::Member => self.member(arguments, Match::Equal),
            Listing::Assq => self.association(arguments, Match::Same),
            Listing::Assoc => self.association(arguments, Match::Equal),
            Listing::IsNull => Ok(Value::Boolean(value_at(arguments, 0)? == Value::Empty)),
            Listing::IsPair => Ok(Value::Boolean(matches!(
                value_at(arguments, 0)?,
                Value::Pair(_)
            ))),
            Listing::IsList => self.is_a_list(value_at(arguments, 0)?),
            Listing::Iota => self.iota(arguments),
        }
    }

    fn part_at(&self, arguments: &[Value], path: &[Part]) -> Result<Value, Fault> {
        let value = value_at(arguments, 0)?;
        let mut found = value;
        for part in path {
            let Value::Pair(spot) = found else {
                let expected = if path.len() == 1 {
                    "a pair"
                } else {
                    "a longer list"
                };
                return Err(self.wrong_type(0, (expected, value)));
            };
            let pair = self.pair(spot)?;
            found = match part {
                Part::First => pair.first,
                Part::Rest => pair.rest,
            };
        }
        Ok(found)
    }

    fn append(&mut self, arguments: &[Value]) -> Result<Value, Fault> {
        let Some((last, _)) = arguments.split_last() else {
            return Ok(Value::Empty);
        };
        let mut joined = *last;
        for place in (0..arguments.len() - 1).rev() {
            let items = self.list_at(arguments, place)?;
            joined = self.list_before(&items, joined)?;
        }
        Ok(joined)
    }

    fn length(&mut self, arguments: &[Value]) -> Result<Value, Fault> {
        let value = value_at(arguments, 0)?;
        let mut rest = value;
        let mut count = 0;
        while let Value::Pair(spot) = rest {
            self.budget.step(1)?;
            count += 1;
            rest = self.pair(spot)?.rest;
        }
        if rest == Value::Empty {
            Ok(Value::Integer(count))
        } else {
            Err(self.wrong_type(0, ("a list", value)))
        }
    }

    fn is_a_list(&mut self, value: Value) -> Result<Value, Fault> {
        let mut rest = value;
        while let Value::Pair(spot) = rest {
            self.budget.step(1)?;
            rest = self.pair(spot)?.rest;
        }
        Ok(Value::Boolean(rest == Value::Empty))
    }

    fn past_the_end(&self, arguments: &[Value]) -> Result<Fault, Fault> {
        let place = self.integer_at(arguments, 1)?;
        Ok(out_of_range(
            1,
            "a place inside the list",
            place.to_string(),
        ))
    }

    fn tail(&mut self, arguments: &[Value]) -> Result<Value, Fault> {
        let list = value_at(arguments, 0)?;
        if !matches!(list, Value::Pair(_) | Value::Empty) {
            return Err(self.wrong_type(0, ("a list", list)));
        }
        let mut left = self.integer_at(arguments, 1)?;
        if left < 0 {
            return Err(self.past_the_end(arguments)?);
        }
        let mut rest = list;
        while left > 0 {
            self.budget.step(1)?;
            let Value::Pair(spot) = rest else {
                return Err(self.past_the_end(arguments)?);
            };
            rest = self.pair(spot)?.rest;
            left -= 1;
        }
        Ok(rest)
    }

    fn matches(&mut self, how: Match, pair: (Value, Value)) -> Result<bool, Fault> {
        match how {
            Match::Same => Ok(pair.0.is_equivalent_to(pair.1)),
            Match::Equal => self.are_equal(pair.0, pair.1),
        }
    }

    fn member(&mut self, arguments: &[Value], how: Match) -> Result<Value, Fault> {
        let value = value_at(arguments, 0)?;
        let list = value_at(arguments, 1)?;
        let mut rest = list;
        while let Value::Pair(spot) = rest {
            self.budget.step(1)?;
            let pair = self.pair(spot)?;
            if self.matches(how, (value, pair.first))? {
                return Ok(rest);
            }
            rest = pair.rest;
        }
        if rest == Value::Empty {
            Ok(Value::Boolean(false))
        } else {
            Err(self.wrong_type(1, ("a list", list)))
        }
    }

    fn association(&mut self, arguments: &[Value], how: Match) -> Result<Value, Fault> {
        let value = value_at(arguments, 0)?;
        let list = value_at(arguments, 1)?;
        let mut rest = list;
        while let Value::Pair(spot) = rest {
            self.budget.step(1)?;
            let pair = self.pair(spot)?;
            let Value::Pair(entry) = pair.first else {
                return Err(self.wrong_type(1, ("a list of pairs", list)));
            };
            let name = self.pair(entry)?.first;
            if self.matches(how, (value, name))? {
                return Ok(pair.first);
            }
            rest = pair.rest;
        }
        if rest == Value::Empty {
            Ok(Value::Boolean(false))
        } else {
            Err(self.wrong_type(1, ("a list", list)))
        }
    }

    fn iota(&mut self, arguments: &[Value]) -> Result<Value, Fault> {
        let count = self.integer_at(arguments, 0)?;
        if count < 0 {
            return Err(out_of_range(0, "a count of 0 or more", count.to_string()));
        }
        let start = if arguments.len() > 1 {
            self.number_at(arguments, 1)?
        } else {
            Number::Integer(0)
        };
        let step = if arguments.len() > 2 {
            self.number_at(arguments, 2)?
        } else {
            Number::Integer(1)
        };
        let mut numbers = Vec::new();
        for index in 0..count {
            self.budget.step(1)?;
            let number = start.plus(step.times(Number::Integer(index))?)?;
            numbers.push(number.into());
        }
        self.list(&numbers)
    }
}
