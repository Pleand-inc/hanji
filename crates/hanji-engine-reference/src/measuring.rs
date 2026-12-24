use hanji_engine::terminal::{Size, Terminal};

use crate::failure::Failure;
use crate::reference_side::Reference;

pub const BYTES_OF_A_BLOCK: usize = 64 * 1_024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Taker {
    Engine,
    Reference,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Measured {
    pub text: String,
    pub holds: bool,
}

#[derive(Debug)]
pub enum Screen {
    OfTheEngine(Box<Terminal>),
    OfTheReference(Reference),
}

impl Screen {
    pub fn new(taker: Taker, size: Size) -> Result<Self, Failure> {
        Ok(match taker {
            Taker::Engine => {
                Self::OfTheEngine(Box::new(Terminal::new(size).map_err(Failure::Engine)?))
            }
            Taker::Reference => Self::OfTheReference(Reference::new(size)?),
        })
    }

    pub fn take_in_blocks(&mut self, bytes: &[u8]) {
        for block in bytes.chunks(BYTES_OF_A_BLOCK) {
            match self {
                Self::OfTheEngine(terminal) => terminal.take(block),
                Self::OfTheReference(reference) => reference.take(block),
            }
        }
    }

    pub fn compress_all(&mut self) -> Result<(), Failure> {
        match self {
            Self::OfTheEngine(_) => Ok(()),
            Self::OfTheReference(reference) => reference.compress_all(),
        }
    }
}

#[must_use]
pub fn repeated_to(bytes: &[u8], count: usize) -> Vec<u8> {
    bytes.iter().copied().cycle().take(count).collect()
}

#[cfg(test)]
mod tests {
    use super::repeated_to;

    #[test]
    fn an_input_is_repeated_to_its_length() {
        assert_eq!(repeated_to(b"abc", 7), b"abcabca");
        assert_eq!(repeated_to(b"", 7), b"");
    }
}
