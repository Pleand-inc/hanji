const FIRST_LETTER_OF_LINE_DRAWING: char = '_';
const LETTER_THAT_NAMES_LINE_DRAWING: u8 = b'0';
const LINE_DRAWING: [char; 32] = [
    ' ', '◆', '▒', '␉', '␌', '␍', '␊', '°', '±', '␤', '␋', '┘', '┐', '┌', '└', '┼', '⎺', '⎻', '─',
    '⎼', '⎽', '├', '┤', '┴', '┬', '│', '≤', '≥', 'π', '≠', '£', '·',
];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CharacterSet {
    #[default]
    Ascii,
    LineDrawing,
}

impl CharacterSet {
    pub fn named_by(letter: u8) -> Self {
        if letter == LETTER_THAT_NAMES_LINE_DRAWING {
            Self::LineDrawing
        } else {
            Self::Ascii
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Slot {
    #[default]
    First,
    Second,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct CharacterSets {
    pub first: CharacterSet,
    pub second: CharacterSet,
    pub in_use: Slot,
}

impl CharacterSets {
    pub fn choose(&mut self, slot: Slot) {
        self.in_use = slot;
    }

    pub fn fill(&mut self, slot: Slot, set: CharacterSet) {
        match slot {
            Slot::First => self.first = set,
            Slot::Second => self.second = set,
        }
    }

    fn set_in_use(self) -> CharacterSet {
        match self.in_use {
            Slot::First => self.first,
            Slot::Second => self.second,
        }
    }

    pub fn leave_letters_as_they_are(self) -> bool {
        self.set_in_use() == CharacterSet::Ascii
    }

    pub fn shown(self, character: char) -> char {
        match self.set_in_use() {
            CharacterSet::Ascii => character,
            CharacterSet::LineDrawing => drawn(character).unwrap_or(character),
        }
    }
}

fn drawn(character: char) -> Option<char> {
    let place = u32::from(character).checked_sub(u32::from(FIRST_LETTER_OF_LINE_DRAWING))?;
    LINE_DRAWING.get(usize::try_from(place).ok()?).copied()
}
