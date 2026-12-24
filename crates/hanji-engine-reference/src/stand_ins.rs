use std::collections::HashMap;

use hanji_engine::terminal::{Kind, ReadCell, Size};

use crate::failure::Failure;
use crate::reference_side::Reference;
use crate::shown::{Shown, ShownCell};

const FIRST_OF_ONE_CELL: u32 = 0x0010_F000;
const FIRST_OF_TWO_CELLS: u32 = 0x0003_C000;
const MOST_STAND_INS: u32 = 0x0FF0;
const FRESH_SCREEN: &str = "\x1Bc";
const SIZE_FOR_ONE_CHARACTER_BEHIND_ANOTHER: Size = Size {
    columns: 8,
    rows: 1,
};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Character {
    pub text: String,
    pub kind: Kind,
}

impl Character {
    #[must_use]
    pub fn of(cell: &ReadCell) -> Self {
        Self {
            text: cell.points.as_slice().iter().collect(),
            kind: cell.kind,
        }
    }
}

#[derive(Debug)]
pub struct StandIns {
    reference: Reference,
    characters_after: HashMap<String, Vec<Character>>,
    characters: Vec<Character>,
}

impl StandIns {
    pub fn new() -> Result<Self, Failure> {
        Ok(Self {
            reference: Reference::new(SIZE_FOR_ONE_CHARACTER_BEHIND_ANOTHER)?,
            characters_after: HashMap::new(),
            characters: Vec::new(),
        })
    }

    pub fn characters_after(&mut self, output: &str) -> Vec<Character> {
        if let Some(characters) = self.characters_after.get(output) {
            return characters.clone();
        }
        self.reference
            .take([FRESH_SCREEN, output].concat().as_bytes());
        let characters = self
            .reference
            .screen()
            .map_or_default(|shown| self.characters_in(shown));
        self.characters_after
            .insert(output.to_owned(), characters.clone());
        characters
    }

    fn characters_in(&self, mut shown: Shown) -> Vec<Character> {
        self.show_what_they_stand_for(&mut shown);
        shown
            .rows
            .into_iter()
            .flatten()
            .filter(|cell| [Kind::OneCell, Kind::FirstOfTwo].contains(&cell.kind))
            .map(|cell| Character {
                text: cell.points.into_iter().collect(),
                kind: cell.kind,
            })
            .collect()
    }

    pub fn stand_in_for(&mut self, character: &Character) -> String {
        let place = self.characters.iter().position(|held| held == character);
        let place = place.unwrap_or_else(|| {
            self.characters.push(character.clone());
            self.characters.len() - 1
        });
        let first = if character.kind == Kind::FirstOfTwo {
            FIRST_OF_TWO_CELLS
        } else {
            FIRST_OF_ONE_CELL
        };
        u32::try_from(place)
            .ok()
            .filter(|place| *place < MOST_STAND_INS)
            .and_then(|place| char::from_u32(first + place))
            .map_or_else(|| character.text.clone(), String::from)
    }

    pub fn show_what_they_stand_for(&self, shown: &mut Shown) {
        for cell in shown.rows.iter_mut().flatten() {
            self.show_what_stands_in(cell);
        }
    }

    fn show_what_stands_in(&self, cell: &mut ShownCell) {
        if let [first, further @ ..] = cell.points.as_slice()
            && let Some(character) = self.character_behind(*first)
        {
            cell.points = character.text.chars().chain(further.to_vec()).collect();
            if character.kind == Kind::Empty {
                cell.kind = Kind::Empty;
            }
        }
    }

    fn character_behind(&self, stand_in: char) -> Option<&Character> {
        let first = if u32::from(stand_in) < FIRST_OF_ONE_CELL {
            FIRST_OF_TWO_CELLS
        } else {
            FIRST_OF_ONE_CELL
        };
        let place = u32::from(stand_in).checked_sub(first)?;
        self.characters.get(usize::try_from(place).ok()?)
    }
}

#[cfg(test)]
mod tests {
    use super::{Character, StandIns};
    use hanji_engine::terminal::Kind;

    fn character(text: &str, kind: Kind) -> Character {
        Character {
            text: text.to_owned(),
            kind,
        }
    }

    #[test]
    fn a_stand_in_takes_the_cells_of_what_it_stands_for_and_is_read_as_it() {
        let mut stand_ins = StandIns::new().unwrap();
        for held in [
            character("\u{2E3B}", Kind::OneCell),
            character("n\u{303}", Kind::FirstOfTwo),
        ] {
            let stand_in = stand_ins.stand_in_for(&held);
            assert_eq!(stand_ins.stand_in_for(&held), stand_in);
            assert_eq!(
                stand_ins.characters_after(&[stand_in.as_str(), "x"].concat()),
                [held, character("x", Kind::OneCell)]
            );
        }
    }

    #[test]
    fn a_mark_behind_a_stand_in_joins_what_it_stands_for() {
        let mut stand_ins = StandIns::new().unwrap();
        let stand_in = stand_ins.stand_in_for(&character("ab", Kind::OneCell));
        assert_eq!(
            stand_ins.characters_after(&[stand_in.as_str(), "\u{301}"].concat()),
            [character("ab\u{301}", Kind::OneCell)]
        );
    }
}
