use crate::failure::{Cause, Fault, Kind};
use crate::names::{Names, Symbol};
use crate::place::Span;
use crate::value::{Spot, Value};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pair {
    pub first: Value,
    pub rest: Value,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Closure {
    pub lambda: usize,
    pub frame: Option<Spot>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Frame {
    pub parent: Option<Spot>,
    pub first: usize,
    pub count: usize,
}

pub type Entry = (Symbol, Value);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Waiting {
    pub lambda: usize,
    pub span: Span,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Raised {
    pub kind: Kind,
    pub message: String,
    pub expected: String,
    pub found: String,
    pub cause: Cause,
    pub span: Span,
    pub calls: Vec<Waiting>,
}

impl Raised {
    pub fn bytes_of_its_text(&self) -> usize {
        self.message.len() + self.expected.len() + self.found.len()
    }
}

#[derive(Clone, Default, Debug)]
pub struct Store {
    pub pairs: Vec<Pair>,
    pub texts: Vec<Box<str>>,
    pub tables: Vec<Vec<Entry>>,
    pub closures: Vec<Closure>,
    pub frames: Vec<Frame>,
    pub slots: Vec<Option<Value>>,
    pub failures: Vec<Raised>,
}

#[derive(Clone, Default, Debug)]
pub struct World {
    pub is_kept: bool,
    pub store: Store,
    pub names: Names,
    pub globals: Vec<Option<Value>>,
}

impl World {
    pub fn to_keep() -> Self {
        Self {
            is_kept: true,
            ..Self::default()
        }
    }

    pub fn spot_of_the_next<Kept>(&self, values: &[Kept]) -> Result<Spot, Fault> {
        u32::try_from(values.len()).map_or_else(
            |cause| Err(Fault::internal(&format!("the place of a value ({cause})"))),
            |index| {
                Ok(Spot {
                    kept: self.is_kept,
                    index,
                })
            },
        )
    }
}
