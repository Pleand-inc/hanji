use std::collections::HashMap;

use crate::failure::Fault;

const MOST_LETTERS_OF_A_TOLD_NAME: usize = 60;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Symbol(u32);

impl Symbol {
    pub fn position(self) -> usize {
        usize::try_from(self.0).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Default, Debug)]
pub struct Names {
    first: usize,
    words: Vec<String>,
    symbols: HashMap<String, Symbol>,
}

impl Names {
    pub fn after(other: &Self) -> Self {
        Self {
            first: other.first + other.words.len(),
            words: Vec::new(),
            symbols: HashMap::new(),
        }
    }

    pub fn holds(&self, symbol: Symbol) -> bool {
        symbol.position() >= self.first
    }

    pub fn symbol_of(&self, word: &str) -> Option<Symbol> {
        self.symbols.get(word).copied()
    }

    pub fn word(&self, symbol: Symbol) -> Option<&str> {
        let position = symbol.position().checked_sub(self.first)?;
        self.words.get(position).map(String::as_str)
    }

    pub fn add(&mut self, word: &str) -> Result<Symbol, Fault> {
        if let Some(symbol) = self.symbol_of(word) {
            return Ok(symbol);
        }
        let Ok(number) = u32::try_from(self.first + self.words.len()) else {
            return Err(Fault::internal("the number of a name"));
        };
        let symbol = Symbol(number);
        self.words.push(word.to_owned());
        self.symbols.insert(word.to_owned(), symbol);
        Ok(symbol)
    }
}

pub fn is_a_property(word: &str) -> bool {
    word.starts_with(':')
}

pub fn as_told(name: &str) -> String {
    let start: String = name.chars().take(MOST_LETTERS_OF_A_TOLD_NAME).collect();
    if start.len() < name.len() {
        format!("{start}…")
    } else {
        start
    }
}
