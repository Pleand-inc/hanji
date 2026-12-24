use std::collections::TryReserveError;

use super::pieces::{
    EMPTY_WITH_A_LOOK_ALONE, GAP_AT_ANOTHER_WIDTH, Piece, Pieces, cells_of_the_kind,
};
use super::wrapping::Wrapping;
use super::{CELLS_AT_WHICH_A_LINE_IS_FULL, EndOfTheText, History, WrappedRows, distance};
use crate::cell::Cell;
use crate::look::Color;
use crate::look_table::{LookNumber, LookTable};
use crate::row::Row;

#[derive(Clone, Copy, Debug)]
pub struct LastRows {
    pub count: usize,
    pub left_out: usize,
}

#[derive(Debug)]
pub struct StartOfALine {
    index: usize,
    pub rows: usize,
    cells: u16,
    gap: Option<Cell>,
}

#[derive(Clone, Copy, Debug)]
pub struct Beginning {
    pub rows_above_the_line_that_goes_on: usize,
    pub row_in_the_line_that_goes_on: usize,
}

#[derive(Debug, Default)]
struct Cut {
    bytes: u32,
    cells: u16,
    end_of_the_text: EndOfTheText,
}

impl EndOfTheText {
    fn gap_with_a_background(self, looks: &LookTable) -> Option<Cell> {
        Some(self.look_of_the_gap)
            .filter(|gap| looks.look(*gap).background != Color::Default)
            .map(Cell::empty)
    }
}

impl History {
    pub(super) fn end_of_the_line(&self, index: usize) -> u32 {
        self.lines
            .get(index + 1)
            .map_or(self.blocks.end(), |next| next.place)
    }

    pub(super) fn pieces_of(&self, line: usize, cells: u16) -> Pieces<impl Iterator<Item = u8>> {
        let end = self.end_of_the_line(line);
        let place = self.lines.get(line).map_or(end, |line| line.place);
        Pieces::new(self.blocks.bytes_between(place, end), cells)
    }

    fn cells_of_the_line_at(&self, index: usize, columns: u16) -> u16 {
        let Some(line) = self.lines.get(index) else {
            return 0;
        };
        if columns == self.columns || line.was_trimmed {
            return line.cells;
        }
        let end = self.end_of_the_line(index);
        let goes_on = self.last_row_goes_on && index + 1 == self.lines.len();
        let last_byte = self.blocks.last_byte_that_is_not_zero(line.place, end);
        if !goes_on && last_byte.map(char::from) == Some(EMPTY_WITH_A_LOOK_ALONE) {
            return self
                .pieces_of(index, line.cells)
                .cells_up_to_the_last_of_the_line();
        }
        let empty_cells = self.blocks.zeros_at_the_end_of(line.place, end);
        line.cells
            .saturating_sub(u16::try_from(empty_cells).unwrap_or(u16::MAX))
    }

    pub(super) fn rows_of_the_line_at(&self, index: usize, columns: u16) -> usize {
        let cells = self.cells_of_the_line_at(index, columns);
        let is_wrapped_by_a_division = self
            .lines
            .get(index)
            .is_none_or(|line| !line.has_characters_of_two_cells);
        if is_wrapped_by_a_division {
            return usize::from(cells.div_ceil(columns).max(1));
        }
        let mut wrapping = Wrapping::new(columns);
        let mut pieces = self.pieces_of(index, cells);
        while let Some(piece) = pieces.next_piece() {
            match piece {
                Piece::Gap(_) => {}
                Piece::Cell(cell, _) => {
                    wrapping.place(cells_of_the_kind(cell.kind()));
                }
            }
        }
        wrapping.row() + 1
    }

    pub fn rows_from(&self, first: usize, count: usize) -> Result<Vec<Row>, TryReserveError> {
        let end = first.saturating_add(count).min(self.count_of_rows());
        let mut rows = Vec::new();
        rows.try_reserve_exact(end.saturating_sub(first))?;
        let mut line = self.line_of_the_row(first);
        while first + rows.len() < end && line < self.lines.len() {
            let next = first + rows.len();
            let before_the_line = self.rows_before_the_line(line);
            let wanted = next.saturating_sub(before_the_line)..end - before_the_line;
            let mut wrapped = WrappedRows::new(self.columns, wanted)?;
            self.read_the_line_with_its_end(line, &mut wrapped)?;
            rows.append(&mut wrapped.into_rows());
            line += 1;
        }
        Ok(rows)
    }

    fn line_of_the_row(&self, row: usize) -> usize {
        let Some(oldest) = self.lines.front() else {
            return 0;
        };
        self.lines
            .partition_point(|line| distance(oldest.first_row, line.first_row) <= row)
            .saturating_sub(1)
    }

    fn rows_before_the_line(&self, index: usize) -> usize {
        match (self.lines.front(), self.lines.get(index)) {
            (Some(oldest), Some(line)) => distance(oldest.first_row, line.first_row),
            (None, _) | (_, None) => self.count_of_rows(),
        }
    }

    fn has_the_gaps_that_were_written(&self, index: usize, columns: u16) -> bool {
        columns == self.columns && self.lines.get(index).is_some_and(|line| !line.was_trimmed)
    }

    fn read_the_line(&self, index: usize, rows: &mut WrappedRows) -> Result<(), TryReserveError> {
        let cells = self.cells_of_the_line_at(index, rows.columns());
        self.read_the_first_cells_of_the_line((index, cells), rows)
    }

    fn read_the_first_cells_of_the_line(
        &self,
        (index, cells): (usize, u16),
        rows: &mut WrappedRows,
    ) -> Result<(), TryReserveError> {
        let mut pieces = self.pieces_of(index, cells);
        let are_its_gaps_there = self.has_the_gaps_that_were_written(index, rows.columns());
        while !rows.has_all_that_is_wanted()
            && let Some(piece) = pieces.next_piece()
        {
            match piece {
                Piece::Gap(look) if are_its_gaps_there => rows.note_a_gap(look),
                Piece::Gap(_) => {}
                Piece::Cell(cell, link) => {
                    rows.add(cell)?;
                    let further_points = pieces.further_points();
                    rows.complete_the_last_cell(further_points.as_slice(), link)?;
                }
            }
        }
        Ok(())
    }

    fn read_the_line_with_its_end(
        &self,
        index: usize,
        rows: &mut WrappedRows,
    ) -> Result<(), TryReserveError> {
        self.read_the_line(index, rows)?;
        if self.last_row_goes_on && index + 1 == self.lines.len() {
            rows.end_the_present_row_softly();
        }
        Ok(())
    }

    pub fn read_the_line_that_goes_on(
        &self,
        rows: &mut WrappedRows,
        next: Option<&Row>,
    ) -> Result<usize, TryReserveError> {
        let Some(last) = self.lines.len().checked_sub(1) else {
            return Ok(0);
        };
        if !self.last_row_goes_on {
            return Ok(0);
        }
        self.read_the_line(last, rows)?;
        let cells_read = self.cells_of_the_line_at(last, rows.columns());
        let cells = self.lines.back().map_or(0, |line| line.cells);
        let empty_cells_left = usize::from(cells.saturating_sub(cells_read));
        if next.is_none_or(|row| !self.has_a_gap_that_nothing_needs(row)) {
            return Ok(empty_cells_left);
        }
        let gap = Cell::empty(self.end_of_the_text.look_of_the_gap);
        if gap == Cell::empty(LookNumber::DEFAULT) {
            return Ok(empty_cells_left + 1);
        }
        rows.add(gap)?;
        Ok(empty_cells_left)
    }

    pub fn read_the_last_line_as_one_that_ends(
        &self,
        rows: &mut WrappedRows,
        looks: &LookTable,
    ) -> Result<(), TryReserveError> {
        let last = self.lines.len().checked_sub(1).zip(self.lines.back());
        let Some((index, line)) = last.filter(|_| self.last_row_goes_on) else {
            return Ok(());
        };
        let gap = self
            .end_of_the_text
            .gap_with_a_background(looks)
            .filter(|_| self.leaves_a_gap());
        let cells = if gap.is_some() {
            line.cells
        } else {
            self.pieces_of(index, line.cells)
                .cells_up_to_the_last_of_the_line()
        };
        self.read_the_first_cells_of_the_line((index, cells), rows)?;
        gap.map_or(Ok(()), |gap| rows.add(gap).map(drop))
    }

    pub fn line_that_goes_on_into_the_last_rows(
        &self,
        count: usize,
        looks: &LookTable,
    ) -> Option<StartOfALine> {
        let first_of_the_last = self.count_of_rows().saturating_sub(count);
        let index = self.line_of_the_row(first_of_the_last);
        let rows = first_of_the_last
            .checked_sub(self.rows_before_the_line(index))
            .filter(|rows| *rows > 0)?;
        let cut = self.cut_after((index, rows));
        let gap = cut.end_of_the_text.gap_with_a_background(looks);
        let cells = if gap.is_some() {
            cut.cells
        } else {
            self.pieces_of(index, cut.cells)
                .cells_up_to_the_last_of_the_line()
        };
        Some(StartOfALine {
            index,
            rows,
            cells,
            gap,
        })
    }

    pub fn wrap_the_start_of_a_line(
        &self,
        start: &StartOfALine,
        columns: u16,
    ) -> Result<Vec<Row>, TryReserveError> {
        let mut rows = WrappedRows::new(columns, 0..usize::MAX)?;
        self.read_the_first_cells_of_the_line((start.index, start.cells), &mut rows)?;
        if let Some(gap) = start.gap {
            rows.add(gap)?;
        }
        Ok(rows.into_rows())
    }

    pub fn beginning_of_the_last_rows_at(&self, columns: u16, count: usize) -> Beginning {
        let first = self.count_of_rows().saturating_sub(count);
        let index = self.line_of_the_row(first);
        let rows_before = first.saturating_sub(self.rows_before_the_line(index));
        let cells_before = self.cut_after((index, rows_before)).cells;
        let row = self.row_of_the_cell_at(columns, (index, cells_before));
        let end = self.lines.len() - usize::from(self.last_row_goes_on);
        if index >= end {
            return Beginning {
                rows_above_the_line_that_goes_on: 0,
                row_in_the_line_that_goes_on: row,
            };
        }
        let rows_of_the_later_lines: usize = (index + 1..end)
            .map(|line| self.rows_of_the_line_at(line, columns))
            .sum();
        Beginning {
            rows_above_the_line_that_goes_on: rows_of_the_later_lines
                + self.rows_of_the_line_at(index, columns).saturating_sub(row),
            row_in_the_line_that_goes_on: 0,
        }
    }

    fn row_of_the_cell_at(&self, columns: u16, (index, cell): (usize, u16)) -> usize {
        let mut wrapping = Wrapping::new(columns);
        let mut pieces = self.pieces_of(index, u16::MAX);
        let mut cells_placed = 0;
        while cells_placed <= cell
            && let Some(piece) = pieces.next_piece()
        {
            if let Piece::Cell(placed, _) = piece {
                let cells = cells_of_the_kind(placed.kind());
                wrapping.place(cells);
                cells_placed += cells;
            }
        }
        wrapping.row()
    }

    fn lines_before_the_last_rows(&self, rows: usize) -> usize {
        let Some(oldest) = self.lines.front() else {
            return 0;
        };
        let first = self.count_of_rows().saturating_sub(rows);
        self.lines
            .partition_point(|line| distance(oldest.first_row, line.first_row) < first)
    }

    pub fn last_rows_at(
        &self,
        columns: u16,
        wanted: LastRows,
    ) -> Result<Vec<Row>, TryReserveError> {
        let LastRows { count, left_out } = wanted;
        let is_left_out = self.last_row_goes_on && columns != self.columns;
        let end = if left_out > 0 {
            self.lines_before_the_last_rows(left_out)
        } else {
            self.lines.len() - usize::from(is_left_out)
        };
        let mut first = end;
        let mut found = 0;
        while found < count && first > 0 {
            first -= 1;
            found += self.rows_of_the_line_at(first, columns);
        }
        let mut left_out = found.saturating_sub(count);
        let mut rows = Vec::new();
        rows.try_reserve_exact(found.min(count))?;
        for line in first..end {
            let mut wrapped = WrappedRows::new(columns, left_out..usize::MAX)?;
            self.read_the_line_with_its_end(line, &mut wrapped)?;
            rows.append(&mut wrapped.into_rows());
            left_out = 0;
        }
        Ok(rows)
    }

    pub fn change_the_columns(&mut self, columns: u16) {
        if columns == self.columns {
            return;
        }
        if self.last_row_goes_on {
            self.drop_the_last_line();
        }
        let mut row = self.end_of_the_rows;
        for index in 0..self.lines.len() {
            let cells = self.cells_of_the_line_at(index, columns);
            let rows = self.rows_of_the_line_at(index, columns);
            if let Some(line) = self.lines.get_mut(index) {
                line.cells = cells;
                line.was_trimmed = true;
                line.first_row = row;
            }
            row = row.wrapping_add(u32::try_from(rows).unwrap_or(u32::MAX));
        }
        self.end_of_the_rows = row;
        self.columns = columns;
        self.begin_another_numbering();
    }

    fn drop_the_last_line(&mut self) {
        if let Some(line) = self.lines.pop_back() {
            self.blocks.cut_at(line.place);
            self.end_of_the_rows = line.first_row;
            self.last_row_goes_on = false;
            self.gave_rows_back = true;
        }
    }

    pub fn give_the_last_rows_back(&mut self, count: usize) {
        if count > 0 {
            self.drop_the_last_rows(count);
            self.begin_another_numbering();
        }
    }

    fn drop_the_last_rows(&mut self, count: usize) {
        let mut left = count;
        while left > 0
            && let Some(line) = self.lines.back()
        {
            let rows = distance(line.first_row, self.end_of_the_rows);
            if rows <= left {
                self.drop_the_last_line();
                left -= rows;
            } else {
                self.cut_the_last_line_after(rows - left);
                left = 0;
            }
        }
    }

    fn cut_the_last_line_after(&mut self, rows: usize) {
        let last = self.lines.len().saturating_sub(1);
        let cut = self.cut_after((last, rows));
        if !self.has_the_gaps_that_were_written(last, self.columns) {
            self.forget_the_gaps_of_the_line(last);
        }
        if let Some(line) = self.lines.back_mut() {
            line.cells = cut.cells;
            line.was_trimmed = false;
            self.blocks.cut_at(line.place.wrapping_add(cut.bytes));
            self.end_of_the_text = cut.end_of_the_text;
            self.end_of_the_rows = line
                .first_row
                .wrapping_add(u32::try_from(rows).unwrap_or(u32::MAX));
            self.last_row_goes_on = cut.cells < CELLS_AT_WHICH_A_LINE_IS_FULL;
            self.gave_rows_back = true;
        }
        let end = self.blocks.end();
        if self.write_the_look_of_the_gap().is_err() {
            self.blocks.cut_at(end);
            self.end_of_the_text.look_of_the_gap = LookNumber::DEFAULT;
        }
    }

    fn forget_the_gaps_of_the_line(&mut self, index: usize) {
        let end = self.end_of_the_line(index);
        let mut from = self.lines.get(index).map_or(end, |line| line.place);
        while let Some(gap) = self.first_gap_between(from, end) {
            self.blocks.write_over(gap, GAP_AT_ANOTHER_WIDTH);
            from = gap.wrapping_add(1);
        }
    }

    fn first_gap_between(&self, from: u32, end: u32) -> Option<u32> {
        let mut pieces = Pieces::new(self.blocks.bytes_between(from, end), u16::MAX);
        while let Some(piece) = pieces.next_piece() {
            if let Piece::Gap(_) = piece {
                let before_it = pieces.bytes_after_the_last_piece().checked_sub(1);
                return before_it.map(|bytes| from.wrapping_add(bytes));
            }
        }
        None
    }

    fn cut_after(&self, (index, rows): (usize, usize)) -> Cut {
        let mut pieces = self.pieces_of(index, self.cells_of_the_line_at(index, self.columns));
        let are_its_gaps_there = self.has_the_gaps_that_were_written(index, self.columns);
        let mut wrapping = Wrapping::new(self.columns);
        let mut cut = Cut::default();
        let mut gap = None;
        while let Some(piece) = pieces.next_piece() {
            let cell = match piece {
                Piece::Gap(look) => {
                    gap = are_its_gaps_there.then_some(look);
                    continue;
                }
                Piece::Cell(cell, _) => cell,
            };
            let cells = cells_of_the_kind(cell.kind());
            let leaves_a_gap = wrapping.cells_in_the_row() < self.columns;
            if wrapping.place(cells).row == rows {
                if leaves_a_gap {
                    cut.end_of_the_text.look_of_the_gap = gap.unwrap_or(cell.look());
                }
                break;
            }
            gap = None;
            cut.cells += cells;
            cut.bytes = pieces.bytes_after_the_last_piece();
            cut.end_of_the_text = EndOfTheText {
                look: pieces.look(),
                link: pieces.link(),
                cells_of_the_last_row: wrapping.cells_in_the_row(),
                look_of_the_gap: LookNumber::DEFAULT,
            };
        }
        cut
    }
}
