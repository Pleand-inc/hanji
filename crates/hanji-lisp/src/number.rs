use std::cmp::Ordering;

use crate::failure::{Fault, Kind};
use crate::value::Value;

const VALUES_OF_THE_LOW_HALF: f64 = 4_294_967_296.0;
const LOW_HALF: i64 = 0xFFFF_FFFF;
const BITS_OF_A_HALF: u32 = 32;
const SIGNS: [char; 2] = ['+', '-'];
const EXPONENTS: [char; 2] = ['e', 'E'];
const NUMBERS_THAT_ARE_NOT_FINITE: [&str; 4] = ["+inf.0", "-inf.0", "+nan.0", "-nan.0"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Number {
    Integer(i64),
    Decimal(f64),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Reading {
    Number(Number),
    DoesNotFit,
    NotANumber,
}

impl From<Number> for Value {
    fn from(number: Number) -> Self {
        match number {
            Number::Integer(integer) => Self::Integer(integer),
            Number::Decimal(decimal) => Self::Decimal(decimal),
        }
    }
}

fn halves_of(integer: i64) -> (f64, f64) {
    let high = i32::try_from(integer >> BITS_OF_A_HALF).map_or(0.0, f64::from);
    let low = u32::try_from(integer & LOW_HALF).map_or(0.0, f64::from);
    (high * VALUES_OF_THE_LOW_HALF, low)
}

fn order_of(one: f64, another: f64) -> Ordering {
    one.partial_cmp(&another).unwrap_or(Ordering::Equal)
}

fn integer_beside_a_decimal(integer: i64, decimal: f64) -> Ordering {
    let (high, low) = halves_of(integer);
    let nearest_decimal = high + low;
    order_of(nearest_decimal, decimal).then_with(|| order_of(low, decimal - high))
}

fn does_not_fit(what: &str) -> Fault {
    Fault::new(Kind::Number, format!("the result of {what} does not fit"))
        .expecting("an integer of 64 bits or a finite decimal")
        .finding("a result out of that range")
}

fn finite(decimal: f64, what: &str) -> Result<Number, Fault> {
    if decimal.is_finite() {
        Ok(Number::Decimal(decimal))
    } else {
        Err(does_not_fit(what))
    }
}

fn whole(integer: Option<i64>, what: &str) -> Result<Number, Fault> {
    integer
        .map(Number::Integer)
        .ok_or_else(|| does_not_fit(what))
}

fn division_by_zero() -> Fault {
    Fault::new(Kind::Number, "a number is divided by zero")
        .expecting("a divisor other than 0")
        .finding("0")
}

impl Number {
    pub fn as_a_decimal(self) -> f64 {
        match self {
            Self::Integer(integer) => {
                let (high, low) = halves_of(integer);
                high + low
            }
            Self::Decimal(decimal) => decimal,
        }
    }

    pub fn compared_with(self, other: Self) -> Ordering {
        match (self, other) {
            (Self::Integer(one), Self::Integer(another)) => one.cmp(&another),
            (Self::Integer(one), Self::Decimal(another)) => integer_beside_a_decimal(one, another),
            (Self::Decimal(one), Self::Integer(another)) => {
                integer_beside_a_decimal(another, one).reverse()
            }
            (Self::Decimal(one), Self::Decimal(another)) => order_of(one, another),
        }
    }

    pub fn is_zero(self) -> bool {
        self.compared_with(Self::Integer(0)).is_eq()
    }

    pub fn is_whole(self) -> bool {
        match self {
            Self::Integer(_) => true,
            Self::Decimal(decimal) => Self::Decimal(decimal.fract()).is_zero(),
        }
    }

    pub fn plus(self, other: Self) -> Result<Self, Fault> {
        if let (Self::Integer(one), Self::Integer(another)) = (self, other) {
            return whole(one.checked_add(another), "the sum");
        }
        finite(self.as_a_decimal() + other.as_a_decimal(), "the sum")
    }

    pub fn minus(self, other: Self) -> Result<Self, Fault> {
        if let (Self::Integer(one), Self::Integer(another)) = (self, other) {
            return whole(one.checked_sub(another), "the difference");
        }
        finite(self.as_a_decimal() - other.as_a_decimal(), "the difference")
    }

    pub fn times(self, other: Self) -> Result<Self, Fault> {
        if let (Self::Integer(one), Self::Integer(another)) = (self, other) {
            return whole(one.checked_mul(another), "the product");
        }
        finite(self.as_a_decimal() * other.as_a_decimal(), "the product")
    }

    pub fn divided_by(self, other: Self) -> Result<Self, Fault> {
        if other.is_zero() {
            return Err(division_by_zero());
        }
        if let (Self::Integer(one), Self::Integer(another)) = (self, other)
            && one.checked_rem(another).unwrap_or(0) == 0
        {
            return whole(one.checked_div(another), "the division");
        }
        finite(self.as_a_decimal() / other.as_a_decimal(), "the division")
    }

    pub fn quotient(self, other: Self) -> Result<Self, Fault> {
        if other.is_zero() {
            return Err(division_by_zero());
        }
        if let (Self::Integer(one), Self::Integer(another)) = (self, other) {
            return whole(one.checked_div(another), "the division");
        }
        finite(
            (self.as_a_decimal() / other.as_a_decimal()).trunc(),
            "the division",
        )
    }

    pub fn remainder(self, other: Self) -> Result<Self, Fault> {
        if other.is_zero() {
            return Err(division_by_zero());
        }
        if let (Self::Integer(one), Self::Integer(another)) = (self, other) {
            return Ok(Self::Integer(one.checked_rem(another).unwrap_or(0)));
        }
        finite(self.as_a_decimal() % other.as_a_decimal(), "the division")
    }

    pub fn modulo(self, other: Self) -> Result<Self, Fault> {
        let rest = self.remainder(other)?;
        let zero = Self::Integer(0);
        let signs_differ = rest.compared_with(zero) != other.compared_with(zero);
        if !rest.is_zero() && signs_differ {
            rest.plus(other)
        } else {
            Ok(rest)
        }
    }

    pub fn without_its_sign(self) -> Result<Self, Fault> {
        match self {
            Self::Integer(integer) => whole(integer.checked_abs(), "the absolute value"),
            Self::Decimal(decimal) => Ok(Self::Decimal(decimal.abs())),
        }
    }

    pub fn rounded_by(self, round: fn(f64) -> f64) -> Self {
        match self {
            Self::Integer(integer) => Self::Integer(integer),
            Self::Decimal(decimal) => Self::Decimal(round(decimal)),
        }
    }

    pub fn like(self, other: Self) -> Self {
        match (self, other) {
            (Self::Integer(_), Self::Decimal(_)) => Self::Decimal(self.as_a_decimal()),
            (Self::Integer(_), Self::Integer(_)) | (Self::Decimal(_), _) => self,
        }
    }

    pub fn written(self) -> String {
        match self {
            Self::Integer(integer) => integer.to_string(),
            Self::Decimal(decimal) => format!("{decimal:?}"),
        }
    }
}

fn is_all_digits(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|character| character.is_ascii_digit())
}

fn is_a_mantissa(text: &str) -> bool {
    text.split_once('.').map_or_else(
        || is_all_digits(text),
        |(before, after)| {
            (is_all_digits(before) && (after.is_empty() || is_all_digits(after)))
                || (before.is_empty() && is_all_digits(after))
        },
    )
}

fn is_a_decimal(text: &str) -> bool {
    text.split_once(EXPONENTS).map_or_else(
        || is_a_mantissa(text),
        |(mantissa, exponent)| {
            is_a_mantissa(mantissa)
                && is_all_digits(exponent.strip_prefix(SIGNS).unwrap_or(exponent))
        },
    )
}

pub fn starts_as_a_number(word: &str) -> bool {
    let unsigned = word.strip_prefix(SIGNS).unwrap_or(word);
    unsigned
        .strip_prefix('.')
        .unwrap_or(unsigned)
        .starts_with(|character: char| character.is_ascii_digit())
}

pub fn number_in(word: &str) -> Reading {
    if NUMBERS_THAT_ARE_NOT_FINITE.contains(&word) {
        return Reading::DoesNotFit;
    }
    let unsigned = word.strip_prefix(SIGNS).unwrap_or(word);
    if is_all_digits(unsigned) {
        return word.parse().map_or(Reading::DoesNotFit, |integer| {
            Reading::Number(Number::Integer(integer))
        });
    }
    if !is_a_decimal(unsigned) {
        return Reading::NotANumber;
    }
    match word.parse::<f64>() {
        Ok(decimal) if decimal.is_finite() => Reading::Number(Number::Decimal(decimal)),
        Ok(_) | Err(_) => Reading::DoesNotFit,
    }
}
