use crate::names::Symbol;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Spot {
    pub kept: bool,
    pub index: u32,
}

impl Spot {
    pub fn position(self) -> usize {
        usize::try_from(self.index).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Object {
    pub kind: u16,
    pub number: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Value {
    Boolean(bool),
    Integer(i64),
    Decimal(f64),
    Symbol(Symbol),
    Empty,
    Text(Spot),
    Pair(Spot),
    Table(Spot),
    Closure(Spot),
    Native(u16),
    Offered(u16),
    Failure(Spot),
    Refusal(Symbol),
    Object(Object),
}

impl Value {
    pub fn is_true(self) -> bool {
        self != Self::Boolean(false)
    }

    pub fn is_a_function(self) -> bool {
        matches!(self, Self::Closure(_) | Self::Native(_) | Self::Offered(_))
    }

    pub fn is_equivalent_to(self, other: Self) -> bool {
        match (self, other) {
            (Self::Decimal(one), Self::Decimal(another)) => one.to_bits() == another.to_bits(),
            (one, another) => one == another,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Function(pub(crate) Value);

impl Function {
    pub(crate) fn outlives_its_evaluation(self) -> bool {
        if let Value::Closure(spot) = self.0 {
            spot.kept
        } else {
            true
        }
    }
}
