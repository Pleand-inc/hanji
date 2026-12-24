use crate::drawing::look::Look;
use crate::pipe::elements::CellPlace;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Empty,
    OneCell,
    FirstOfTwo,
    SecondOfTwo,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell {
    pub kind: Kind,
    pub look: Look,
    end_of_the_text: usize,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Row {
    text: String,
    cells: Vec<Cell>,
}

impl Row {
    pub fn push(&mut self, (kind, look): (Kind, Look), text: &str) {
        self.text.push_str(text);
        self.cells.push(Cell {
            kind,
            look,
            end_of_the_text: self.text.len(),
        });
    }

    #[must_use]
    pub fn cell(&self, column: u16) -> Option<(Cell, &str)> {
        let place = usize::from(column);
        let cell = *self.cells.get(place)?;
        let start = place
            .checked_sub(1)
            .and_then(|before| self.cells.get(before))
            .map_or(0, |before| before.end_of_the_text);
        let text = self.text.get(start..cell.end_of_the_text)?;
        Some((cell, text))
    }

    #[must_use]
    pub fn first_column_of_the_character_at(&self, column: u16) -> u16 {
        match self.cell(column) {
            Some((cell, _)) if cell.kind == Kind::SecondOfTwo => column.saturating_sub(1),
            Some(_) | None => column,
        }
    }

    #[must_use]
    pub fn cells_of_the_character_at(&self, column: u16) -> u8 {
        let first = self.first_column_of_the_character_at(column);
        match self.cell(first) {
            Some((cell, _)) if cell.kind == Kind::FirstOfTwo => 2,
            Some(_) | None => 1,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Dimensions {
    pub columns: u16,
    pub rows: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScreenInUse {
    Main { number_of_the_first_row: u64 },
    Alternate,
}

impl ScreenInUse {
    fn is_the_same_screen_as(self, other: Self) -> bool {
        match (self, other) {
            (Self::Main { .. }, Self::Main { .. }) | (Self::Alternate, Self::Alternate) => true,
            (Self::Main { .. }, Self::Alternate) | (Self::Alternate, Self::Main { .. }) => false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CursorShape {
    Block,
    Bar,
    Underline,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Cursor {
    pub place: CellPlace,
    pub is_hidden: bool,
    pub shape: Option<CursorShape>,
    pub blinks: Option<bool>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ScreenPart {
    pub dimensions: Dimensions,
    pub in_use: ScreenInUse,
    pub numbering: u64,
    pub cursor: Cursor,
    pub changed_rows: Vec<(u16, Row)>,
    pub is_followed_by_more: bool,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Screen {
    dimensions: Dimensions,
    in_use: Option<ScreenInUse>,
    numbering: u64,
    cursor: Cursor,
    rows: Vec<Option<Row>>,
    rows_that_wait_for_the_last_part: Vec<(u16, Row)>,
}

impl Screen {
    pub fn take(&mut self, part: ScreenPart) {
        self.rows_that_wait_for_the_last_part
            .extend(part.changed_rows);
        if part.is_followed_by_more {
            return;
        }
        if self.dimensions != part.dimensions
            || !self
                .in_use
                .is_some_and(|in_use| in_use.is_the_same_screen_as(part.in_use))
        {
            self.rows.clear();
        }
        self.rows.resize(usize::from(part.dimensions.rows), None);
        self.dimensions = part.dimensions;
        self.in_use = Some(part.in_use);
        self.numbering = part.numbering;
        self.cursor = part.cursor;
        for (place, row) in self.rows_that_wait_for_the_last_part.drain(..) {
            if let Some(kept) = self.rows.get_mut(usize::from(place)) {
                *kept = Some(row);
            }
        }
    }

    #[must_use]
    pub fn dimensions(&self) -> Dimensions {
        self.dimensions
    }

    #[must_use]
    pub fn in_use(&self) -> Option<ScreenInUse> {
        self.in_use
    }

    #[must_use]
    pub fn numbering(&self) -> u64 {
        self.numbering
    }

    #[must_use]
    pub fn cursor(&self) -> Cursor {
        self.cursor
    }

    #[must_use]
    pub fn row(&self, row: u16) -> Option<&Row> {
        self.rows.get(usize::from(row))?.as_ref()
    }
}
