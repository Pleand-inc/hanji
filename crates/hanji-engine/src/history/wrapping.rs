use std::collections::TryReserveError;
use std::ops::Range;

use super::pieces::cells_of_the_kind;
use crate::cell::Cell;
use crate::link_table::LinkNumber;
use crate::look_table::LookNumber;
use crate::row::{End, Row};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Placed {
    pub row: usize,
    pub column: u16,
    pub cells: u16,
    pub fills_the_row: bool,
    pub goes_on_from_the_row_above: bool,
}

#[derive(Debug)]
pub struct Wrapping {
    columns: u16,
    row: usize,
    cells_in_the_row: u16,
    goes_on_from_the_row_above: bool,
}

impl Wrapping {
    pub fn new(columns: u16) -> Self {
        Self {
            columns,
            row: 0,
            cells_in_the_row: 0,
            goes_on_from_the_row_above: false,
        }
    }

    pub fn row(&self) -> usize {
        self.row
    }

    pub fn cells_in_the_row(&self) -> u16 {
        self.cells_in_the_row
    }

    fn has_room_for(&self, cells: u16) -> bool {
        self.cells_in_the_row + cells <= self.columns
    }

    fn begin_a_row(&mut self, goes_on_from_the_row_above: bool) {
        self.row += 1;
        self.cells_in_the_row = 0;
        self.goes_on_from_the_row_above = goes_on_from_the_row_above;
    }

    pub fn place(&mut self, cells: u16) -> Placed {
        if !self.has_room_for(cells) {
            self.begin_a_row(true);
        }
        let column = self.cells_in_the_row;
        self.cells_in_the_row += cells;
        Placed {
            row: self.row,
            column,
            cells,
            fills_the_row: self.cells_in_the_row == self.columns,
            goes_on_from_the_row_above: self.goes_on_from_the_row_above,
        }
    }
}

#[derive(Debug)]
pub struct WrappedRows {
    wrapping: Wrapping,
    wanted: Range<usize>,
    rows: Vec<Row>,
    look_of_the_gap: Option<LookNumber>,
}

impl WrappedRows {
    pub fn new(columns: u16, wanted: Range<usize>) -> Result<Self, TryReserveError> {
        let mut rows = Self {
            wrapping: Wrapping::new(columns),
            wanted,
            rows: Vec::new(),
            look_of_the_gap: None,
        };
        rows.make_the_present_row()?;
        Ok(rows)
    }

    pub fn columns(&self) -> u16 {
        self.wrapping.columns
    }

    pub fn present_row(&self) -> usize {
        self.wrapping.row
    }

    pub fn cells_in_the_present_row(&self) -> u16 {
        self.wrapping.cells_in_the_row
    }

    pub fn has_all_that_is_wanted(&self) -> bool {
        self.wrapping.row >= self.wanted.end
    }

    pub fn into_rows(self) -> Vec<Row> {
        self.rows
    }

    pub fn begin_a_line(&mut self) -> Result<(), TryReserveError> {
        self.look_of_the_gap = None;
        self.wrapping.begin_a_row(false);
        self.make_the_present_row()
    }

    fn make_the_present_row(&mut self) -> Result<(), TryReserveError> {
        if self.wanted.contains(&self.wrapping.row) {
            self.rows.try_reserve(1)?;
            self.rows.push(Row::new(self.wrapping.columns)?);
        }
        Ok(())
    }

    fn present_row_when_it_is_wanted(&mut self) -> Option<&mut Row> {
        if self.wanted.contains(&self.wrapping.row) {
            self.rows.last_mut()
        } else {
            None
        }
    }

    pub fn note_a_gap(&mut self, look: LookNumber) {
        self.look_of_the_gap = Some(look);
    }

    pub fn add(&mut self, cell: Cell) -> Result<Placed, TryReserveError> {
        let cells = cells_of_the_kind(cell.kind());
        if !self.wrapping.has_room_for(cells) {
            self.look_of_the_gap.get_or_insert(cell.look());
            self.end_the_present_row_softly();
            self.wrapping.begin_a_row(true);
            self.make_the_present_row()?;
        }
        self.look_of_the_gap = None;
        let placed = self.wrapping.place(cells);
        if let Some(row) = self.present_row_when_it_is_wanted() {
            row.put(placed.column, cell);
        }
        Ok(placed)
    }

    pub fn complete_the_last_cell(
        &mut self,
        further_points: &[char],
        link: Option<LinkNumber>,
    ) -> Result<(), TryReserveError> {
        let end = self.wrapping.cells_in_the_row;
        let Some(row) = self.present_row_when_it_is_wanted() else {
            return Ok(());
        };
        if !further_points.is_empty() {
            row.append_further_points(further_points)?;
        }
        match end.checked_sub(1) {
            Some(last) if link.is_some() => row.give_a_link(row.first_cell_of(last), link),
            Some(_) | None => Ok(()),
        }
    }

    pub fn end_the_present_row_softly(&mut self) {
        let look = self.look_of_the_gap.take().unwrap_or_default();
        let last_column = self.wrapping.columns.saturating_sub(1);
        let is_full = self.wrapping.cells_in_the_row == self.wrapping.columns;
        if let Some(row) = self.present_row_when_it_is_wanted() {
            if !is_full {
                row.put(last_column, Cell::empty(look));
            }
            row.set_the_end(if is_full {
                End::Soft
            } else {
                End::SoftBehindAGap
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{WrappedRows, Wrapping};
    use crate::cell::Cell;
    use crate::look_table::LookNumber;

    #[test]
    fn a_character_of_2_cells_is_not_divided() {
        let mut wrapping = Wrapping::new(3);
        assert_eq!((wrapping.place(2).row, wrapping.row()), (0, 0));
        let second = wrapping.place(2);
        assert_eq!((second.row, second.column), (1, 0));
        assert!(second.goes_on_from_the_row_above);
        assert!(!second.fills_the_row);
        assert!(wrapping.place(1).fills_the_row);
    }

    #[test]
    fn the_rows_that_are_wanted_are_made_and_no_other() {
        let mut rows = WrappedRows::new(2, 1..2).unwrap();
        for letter in "abcdef".chars() {
            rows.add(Cell::of_one(letter, LookNumber::DEFAULT)).unwrap();
        }
        assert!(rows.has_all_that_is_wanted());
        let rows = rows.into_rows();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].points_at(0).as_slice(), ['c']);
        assert!(rows[0].ends_softly());
    }

    #[test]
    fn a_row_that_leaves_its_last_cell_is_told_from_one_that_is_full_of_empty_cells() {
        let mut rows = WrappedRows::new(3, 0..9).unwrap();
        rows.add(Cell::of_one('a', LookNumber::DEFAULT)).unwrap();
        for _ in 0..2 {
            rows.add(Cell::empty(LookNumber::DEFAULT)).unwrap();
        }
        for _ in 0..2 {
            rows.add(Cell::first_of_two('한', LookNumber::DEFAULT))
                .unwrap();
        }
        let rows = rows.into_rows();
        assert!(!rows[0].leaves_a_gap());
        assert!(rows[1].leaves_a_gap());
        assert!(!rows[2].leaves_a_gap());
    }
}
