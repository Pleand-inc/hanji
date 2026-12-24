use crate::place::Place;

const FEWEST_COLUMNS: u16 = 2;
const MOST_COLUMNS: u16 = 1_000;
const FEWEST_ROWS: u16 = 1;
const MOST_ROWS: u16 = 500;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Size {
    pub columns: u16,
    pub rows: u16,
}

impl Size {
    pub(crate) const LARGEST: Self = Self {
        columns: MOST_COLUMNS,
        rows: MOST_ROWS,
    };

    pub(crate) fn has_the_place(self, place: Place) -> bool {
        place.row < self.rows && place.column < self.columns
    }

    pub(crate) fn is_within_the_limits(self) -> bool {
        (FEWEST_COLUMNS..=MOST_COLUMNS).contains(&self.columns)
            && (FEWEST_ROWS..=MOST_ROWS).contains(&self.rows)
    }

    pub(crate) fn last_column(self) -> u16 {
        self.columns.saturating_sub(1)
    }

    pub(crate) fn last_row(self) -> u16 {
        self.rows.saturating_sub(1)
    }
}
