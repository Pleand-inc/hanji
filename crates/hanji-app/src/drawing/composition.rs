use hanji_configuration::pipe::picture::Clusters;

#[derive(Clone, PartialEq, Eq, Debug)]
struct Letter {
    text: String,
    cells: u8,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Composition {
    letters: Vec<Letter>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PlacedComposition {
    pub column: u16,
    pub cells: u16,
    pub clusters: Clusters,
}

impl Composition {
    pub fn push(&mut self, cells: u8, text: &str) {
        self.letters.push(Letter {
            text: text.to_owned(),
            cells,
        });
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.letters.is_empty()
    }

    #[must_use]
    pub fn placed_in_a_row_of(&self, columns: u16, cursor: u16) -> PlacedComposition {
        let mut cells = 0;
        let mut fitting = Vec::new();
        for letter in self.letters.iter().rev() {
            let wider = cells + u16::from(letter.cells);
            if wider > columns {
                break;
            }
            cells = wider;
            fitting.push(letter);
        }
        let mut clusters = Clusters::default();
        let mut column = 0;
        for letter in fitting.iter().rev() {
            clusters.push((column, letter.cells), &letter.text);
            column += u16::from(letter.cells);
        }
        PlacedComposition {
            column: cursor.min(columns.saturating_sub(cells)),
            cells,
            clusters,
        }
    }
}
