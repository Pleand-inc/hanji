use super::tables::{BLOCK_OF_A_ROW, FACTS, KINDS_OF_A_BLOCK};

const ROWS_OF_A_PLANE: usize = 256;

const FACTS_OF_THE_UNLISTED: Facts = Facts {
    boundary: Boundary::Other,
    conjunct: Conjunct::Other,
    width: Width::Narrow,
    is_a_pictograph: false,
    is_ignorable: false,
    takes_a_selector: false,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Boundary {
    Other,
    CarriageReturn,
    LineFeed,
    Control,
    Extend,
    Joiner,
    SpacingMark,
    Prepend,
    Leading,
    Vowel,
    Trailing,
    OpenSyllable,
    ClosedSyllable,
    RegionalIndicator,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Conjunct {
    Other,
    Linker,
    Consonant,
    Extend,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Width {
    Narrow,
    Wide,
    EmojiByDefault,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Facts {
    pub boundary: Boundary,
    pub conjunct: Conjunct,
    pub width: Width,
    pub is_a_pictograph: bool,
    pub is_ignorable: bool,
    pub takes_a_selector: bool,
}

pub fn facts_of(character: char) -> Facts {
    listed_facts_of(character).unwrap_or(FACTS_OF_THE_UNLISTED)
}

fn listed_facts_of(character: char) -> Option<Facts> {
    let [_, plane, row, cell] = u32::from(character).to_be_bytes();
    let row = usize::from(plane) * ROWS_OF_A_PLANE + usize::from(row);
    let block = BLOCK_OF_A_ROW.get(row).copied()?;
    let kinds = KINDS_OF_A_BLOCK.get(usize::from(block))?;
    let kind = kinds.get(usize::from(cell)).copied()?;
    FACTS.get(usize::from(kind)).copied()
}
