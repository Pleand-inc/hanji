use std::cmp::Ordering;

use crate::failure::Fault;
use crate::memory::Memory;
use crate::natives::Numeric;
use crate::natives::arguments::{number_of, value_at};
use crate::number::{Number, Reading, number_in};
use crate::value::Value;

const ONE: Number = Number::Integer(1);
const TWO: Number = Number::Integer(2);
const NEGATIVE_ONE: Number = Number::Integer(-1);
const ZERO: Number = Number::Integer(0);

type Combination = fn(Number, Number) -> Result<Number, Fault>;

fn smaller(one: Number, another: Number) -> Number {
    if another.compared_with(one).is_lt() {
        another.like(one)
    } else {
        one.like(another)
    }
}

fn larger(one: Number, another: Number) -> Number {
    if another.compared_with(one).is_gt() {
        another.like(one)
    } else {
        one.like(another)
    }
}

impl Memory {
    pub fn call_numeric(&mut self, numeric: Numeric, arguments: &[Value]) -> Result<Value, Fault> {
        match numeric {
            Numeric::Add => self.combined(arguments, (ZERO, Number::plus)),
            Numeric::Multiply => self.combined(arguments, (ONE, Number::times)),
            Numeric::Subtract if arguments.len() == 1 => self
                .number_at(arguments, 0)?
                .times(NEGATIVE_ONE)
                .map(Value::from),
            Numeric::Subtract => self.combined_from_the_first(arguments, Number::minus),
            Numeric::Divide if arguments.len() == 1 => ONE
                .divided_by(self.number_at(arguments, 0)?)
                .map(Value::from),
            Numeric::Divide => self.combined_from_the_first(arguments, Number::divided_by),
            Numeric::Min => {
                self.combined_from_the_first(arguments, |one, another| Ok(smaller(one, another)))
            }
            Numeric::Max => {
                self.combined_from_the_first(arguments, |one, another| Ok(larger(one, another)))
            }
            Numeric::Quotient => self.divided_whole(arguments, Number::quotient),
            Numeric::Remainder => self.divided_whole(arguments, Number::remainder),
            Numeric::Modulo => self.divided_whole(arguments, Number::modulo),
            Numeric::Abs => Ok(self.number_at(arguments, 0)?.without_its_sign()?.into()),
            Numeric::Floor => self.rounded(arguments, f64::floor),
            Numeric::Ceiling => self.rounded(arguments, f64::ceil),
            Numeric::Round => self.rounded(arguments, f64::round_ties_even),
            Numeric::Truncate => self.rounded(arguments, f64::trunc),
            Numeric::Equal => self.ordered(arguments, Ordering::is_eq),
            Numeric::Less => self.ordered(arguments, Ordering::is_lt),
            Numeric::Greater => self.ordered(arguments, Ordering::is_gt),
            Numeric::LessOrEqual => self.ordered(arguments, Ordering::is_le),
            Numeric::GreaterOrEqual => self.ordered(arguments, Ordering::is_ge),
            Numeric::IsZero => self.compared_with_zero(arguments, Ordering::is_eq),
            Numeric::IsPositive => self.compared_with_zero(arguments, Ordering::is_gt),
            Numeric::IsNegative => self.compared_with_zero(arguments, Ordering::is_lt),
            Numeric::IsEven => Ok(Value::Boolean(self.is_even(arguments)?)),
            Numeric::IsOdd => Ok(Value::Boolean(!self.is_even(arguments)?)),
            Numeric::IsNumber => Ok(Value::Boolean(number_of(value_at(arguments, 0)?).is_some())),
            Numeric::IsInteger => Ok(Value::Boolean(
                number_of(value_at(arguments, 0)?).is_some_and(Number::is_whole),
            )),
            Numeric::ToText => {
                let text = self.number_at(arguments, 0)?.written();
                self.make_text(text.len(), |_| Ok(text))
            }
            Numeric::FromText => self.number_from_text(arguments),
        }
    }

    fn combined(
        &mut self,
        arguments: &[Value],
        (start, combine): (Number, Combination),
    ) -> Result<Value, Fault> {
        self.budget.step(arguments.len())?;
        (0..arguments.len())
            .try_fold(start, |result, place| {
                combine(result, self.number_at(arguments, place)?)
            })
            .map(Value::from)
    }

    fn combined_from_the_first(
        &mut self,
        arguments: &[Value],
        combine: Combination,
    ) -> Result<Value, Fault> {
        self.budget.step(arguments.len())?;
        let first = self.number_at(arguments, 0)?;
        (1..arguments.len())
            .try_fold(first, |result, place| {
                combine(result, self.number_at(arguments, place)?)
            })
            .map(Value::from)
    }

    fn whole_at(&self, arguments: &[Value], place: usize) -> Result<Number, Fault> {
        let number = self.number_at(arguments, place)?;
        if number.is_whole() {
            Ok(number)
        } else {
            Err(self.wrong_type(place, ("a whole number", number.into())))
        }
    }

    fn divided_whole(&self, arguments: &[Value], divide: Combination) -> Result<Value, Fault> {
        let divisor = self.whole_at(arguments, 1)?;
        divide(self.whole_at(arguments, 0)?, divisor).map(Value::from)
    }

    fn rounded(&self, arguments: &[Value], round: fn(f64) -> f64) -> Result<Value, Fault> {
        Ok(self.number_at(arguments, 0)?.rounded_by(round).into())
    }

    fn ordered(
        &mut self,
        arguments: &[Value],
        is_in_order: fn(Ordering) -> bool,
    ) -> Result<Value, Fault> {
        self.budget.step(arguments.len())?;
        let mut before = self.number_at(arguments, 0)?;
        let mut all_are = true;
        for place in 1..arguments.len() {
            let next = self.number_at(arguments, place)?;
            all_are &= is_in_order(before.compared_with(next));
            before = next;
        }
        Ok(Value::Boolean(all_are))
    }

    fn compared_with_zero(
        &self,
        arguments: &[Value],
        is_so: fn(Ordering) -> bool,
    ) -> Result<Value, Fault> {
        let number = self.number_at(arguments, 0)?;
        Ok(Value::Boolean(is_so(number.compared_with(ZERO))))
    }

    fn is_even(&self, arguments: &[Value]) -> Result<bool, Fault> {
        Ok(self.whole_at(arguments, 0)?.remainder(TWO)?.is_zero())
    }

    fn number_from_text(&mut self, arguments: &[Value]) -> Result<Value, Fault> {
        let spot = self.text_at(arguments, 0)?;
        let bytes = self.text(spot)?.len();
        self.budget.step_for_text(bytes)?;
        Ok(match number_in(self.text(spot)?) {
            Reading::Number(number) => number.into(),
            Reading::DoesNotFit | Reading::NotANumber => Value::Boolean(false),
        })
    }
}
