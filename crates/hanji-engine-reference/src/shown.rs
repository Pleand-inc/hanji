use hanji_engine::terminal::{Kind, Look, Place, ScreenInUse};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ShownCell {
    pub kind: Kind,
    pub points: Vec<char>,
    pub look: Look,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModeName {
    Plain(u16),
    Private(u16),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ShownMode {
    pub name: ModeName,
    pub is_set: bool,
}

pub const PLAIN_MODES: [u16; 1] = [4];

pub const PRIVATE_MODES: [u16; 15] = [
    1, 6, 7, 12, 25, 66, 1000, 1002, 1003, 1004, 1006, 1007, 2004, 2026, 2027,
];

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Shown {
    pub screen: ScreenInUse,
    pub cursor: Place,
    pub is_a_wrap_pending: bool,
    pub keyboard_flags: u8,
    pub modes: Vec<ShownMode>,
    pub rows: Vec<Vec<ShownCell>>,
}

impl Shown {
    #[must_use]
    pub fn first_difference(&self, reference: &Self) -> Option<String> {
        self.difference_beside_the_cells(reference)
            .or_else(|| self.difference_of_the_cells(reference))
    }

    fn difference_beside_the_cells(&self, reference: &Self) -> Option<String> {
        let told = [
            (
                "the screen in use",
                self.screen == reference.screen,
                [
                    format!("{:?}", self.screen),
                    format!("{:?}", reference.screen),
                ],
            ),
            (
                "the cursor",
                self.cursor == reference.cursor,
                [
                    format!("{:?}", self.cursor),
                    format!("{:?}", reference.cursor),
                ],
            ),
            (
                "the pending wrap",
                self.is_a_wrap_pending == reference.is_a_wrap_pending,
                [
                    self.is_a_wrap_pending.to_string(),
                    reference.is_a_wrap_pending.to_string(),
                ],
            ),
            (
                "the keyboard flags",
                self.keyboard_flags == reference.keyboard_flags,
                [
                    self.keyboard_flags.to_string(),
                    reference.keyboard_flags.to_string(),
                ],
            ),
        ];
        told.into_iter()
            .find(|(_, is_the_same, _)| !is_the_same)
            .map(|(what, _, [here, there])| differs(what, &here, &there))
            .or_else(|| self.difference_of_the_modes(reference))
    }

    fn difference_of_the_modes(&self, reference: &Self) -> Option<String> {
        self.modes
            .iter()
            .zip(&reference.modes)
            .find(|(here, there)| here != there)
            .map(|(here, there)| {
                differs(
                    &format!("the mode {:?}", here.name),
                    &here.is_set.to_string(),
                    &there.is_set.to_string(),
                )
            })
    }

    fn difference_of_the_cells(&self, reference: &Self) -> Option<String> {
        if self.rows.len() != reference.rows.len() {
            return Some(differs(
                "the count of the rows",
                &self.rows.len().to_string(),
                &reference.rows.len().to_string(),
            ));
        }
        self.rows
            .iter()
            .zip(&reference.rows)
            .enumerate()
            .find_map(|(row, (here, there))| difference_in_a_row(row, here, there))
    }
}

fn difference_in_a_row(row: usize, here: &[ShownCell], there: &[ShownCell]) -> Option<String> {
    let column =
        (0..here.len().max(there.len())).find(|column| here.get(*column) != there.get(*column))?;
    Some(differs(
        &format!("row {}, column {}", row + 1, column + 1),
        &format!("{:?}", here.get(column)),
        &format!("{:?}", there.get(column)),
    ))
}

fn differs(what: &str, here: &str, there: &str) -> String {
    format!("{what}: the engine has {here}, the reference has {there}")
}

#[cfg(test)]
mod tests {
    use super::{ModeName, Shown, ShownCell, ShownMode};
    use hanji_engine::terminal::{Attribute, Kind, Look, Place, ScreenInUse};

    fn cell(character: char) -> ShownCell {
        ShownCell {
            kind: Kind::OneCell,
            points: vec![character],
            look: Look::default(),
        }
    }

    fn shown() -> Shown {
        Shown {
            screen: ScreenInUse::Main,
            cursor: Place { row: 0, column: 1 },
            is_a_wrap_pending: false,
            keyboard_flags: 0,
            modes: vec![ShownMode {
                name: ModeName::Private(7),
                is_set: true,
            }],
            rows: vec![vec![cell('a'), cell('b')]],
        }
    }

    fn difference_after(change: fn(&mut Shown)) -> String {
        let mut reference = shown();
        change(&mut reference);
        shown().first_difference(&reference).unwrap_or_default()
    }

    #[test]
    fn two_equal_screens_have_no_difference() {
        assert_eq!(shown().first_difference(&shown()), None);
    }

    #[test]
    fn each_part_of_a_screen_can_differ_and_is_named() {
        let told = [
            difference_after(|shown| shown.screen = ScreenInUse::Alternate),
            difference_after(|shown| shown.cursor.column = 0),
            difference_after(|shown| shown.is_a_wrap_pending = true),
            difference_after(|shown| shown.keyboard_flags = 1),
            difference_after(|shown| shown.modes[0].is_set = false),
            difference_after(|shown| shown.rows.clear()),
            difference_after(|shown| shown.rows[0][1].points.push('\u{301}')),
        ];
        let names = [
            "the screen in use: ",
            "the cursor: ",
            "the pending wrap: ",
            "the keyboard flags: ",
            "the mode Private(7): ",
            "the count of the rows: ",
            "row 1, column 2: ",
        ];
        for (text, name) in told.iter().zip(names) {
            assert!(text.starts_with(name), "{text}");
        }
    }

    #[test]
    fn a_cell_differs_by_its_kind_and_by_its_look_too() {
        let by_its_kind = difference_after(|shown| shown.rows[0][0].kind = Kind::FirstOfTwo);
        assert_ne!(by_its_kind, "");
        let by_its_look = difference_after(|shown| {
            shown.rows[0][0].look = Look::default().with(Attribute::Bold);
        });
        assert_ne!(by_its_look, "");
    }
}
