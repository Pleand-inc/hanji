mod state;

use std::collections::TryReserveError;

use crate::cell::Cell;
use crate::held_rows::{HeldRow, HeldRows};
use crate::place::Span;
use crate::reads::ReadRow;
use crate::row::{End, Row};
use crate::size::Size;

#[derive(Debug)]
pub struct Grid {
    rows: Vec<Row>,
    order: Vec<u16>,
    changes: Vec<u64>,
    number_of_a_change_now: u64,
    held: Option<HeldRows>,
    row_of_the_prompt: Option<u16>,
    rows_of_the_prompt_above: u32,
}

impl Grid {
    pub fn new(size: Size) -> Result<Self, TryReserveError> {
        Self::made_of(size, || Row::new(size.columns))
    }

    pub fn cut_to(&self, size: Size, rows_left_out: u16) -> Result<Self, TryReserveError> {
        let mut kept = rows_left_out..;
        let mut grid = Self::made_of(size, || {
            kept.next()
                .and_then(|row| self.row(row))
                .map_or_else(|| Row::new(size.columns), |row| row.cut_to(size.columns))
        })?;
        grid.set_the_end_of(size.last_row(), End::Hard);
        Ok(grid)
    }

    pub fn beginning_with(
        size: Size,
        mut rows: impl Iterator<Item = Row>,
    ) -> Result<Self, TryReserveError> {
        let mut grid = Self::made_of(size, || {
            rows.next().map_or_else(|| Row::new(size.columns), Ok)
        })?;
        grid.set_the_end_of(size.last_row(), End::Hard);
        Ok(grid)
    }

    fn made_of(
        size: Size,
        mut next_row: impl FnMut() -> Result<Row, TryReserveError>,
    ) -> Result<Self, TryReserveError> {
        let mut grid = Self::without_rows(size)?;
        for row in 0..size.rows {
            grid.rows.push(next_row()?);
            grid.order.push(row);
            grid.changes.push(0);
        }
        Ok(grid)
    }

    fn without_rows(size: Size) -> Result<Self, TryReserveError> {
        let count = usize::from(size.rows);
        let mut rows = Vec::new();
        rows.try_reserve_exact(count)?;
        let mut order = Vec::new();
        order.try_reserve_exact(count)?;
        let mut changes = Vec::new();
        changes.try_reserve_exact(count)?;
        Ok(Self {
            rows,
            order,
            changes,
            number_of_a_change_now: 0,
            held: None,
            row_of_the_prompt: None,
            rows_of_the_prompt_above: 0,
        })
    }

    pub fn row(&self, row: u16) -> Option<&Row> {
        let place = self.order.get(usize::from(row))?;
        self.rows.get(usize::from(*place))
    }

    pub fn row_mut(&mut self, row: u16) -> Option<&mut Row> {
        self.count_a_row_as_changed(row);
        self.row_that_was_counted(row)
    }

    fn row_that_was_counted(&mut self, row: u16) -> Option<&mut Row> {
        let place = self.order.get(usize::from(row))?;
        self.rows.get_mut(usize::from(*place))
    }

    pub fn number_the_changes(&mut self, number: u64) {
        self.number_of_a_change_now = number;
    }

    fn number_of_the_change_of(&self, row: u16) -> Option<u64> {
        self.changes.get(usize::from(row)).copied()
    }

    fn count_a_row_as_changed(&mut self, row: u16) {
        if self.number_of_the_change_of(row) == Some(self.number_of_a_change_now) {
            return;
        }
        self.hold_or_give_up(Span {
            first: row,
            end: row.saturating_add(1),
        });
        if let Some(change) = self.changes.get_mut(usize::from(row)) {
            *change = self.number_of_a_change_now;
        }
    }

    pub fn count_as_changed(&mut self, rows: Span) {
        self.hold_or_give_up(rows);
        if let Some(changes) = self.changes.get_mut(rows.indexes()) {
            changes.fill(self.number_of_a_change_now);
        }
    }

    pub fn begin_to_hold(&mut self) -> Result<(), TryReserveError> {
        self.held = Some(HeldRows::new(self.rows.len())?);
        Ok(())
    }

    pub fn end_the_hold(&mut self) {
        self.held = None;
    }

    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    fn hold_or_give_up(&mut self, rows: Span) {
        if self.put_aside(rows).is_err() {
            self.end_the_hold();
        }
    }

    pub fn put_aside(&mut self, rows: Span) -> Result<(), TryReserveError> {
        if self.is_held() {
            for row in rows.numbers() {
                self.put_a_row_aside(row)?;
            }
        }
        Ok(())
    }

    fn put_a_row_aside(&mut self, row: u16) -> Result<(), TryReserveError> {
        if self
            .held
            .as_ref()
            .is_none_or(|held| held.row(row).is_some())
        {
            return Ok(());
        }
        let (Some(standing), Some(number_of_its_change)) =
            (self.row(row), self.number_of_the_change_of(row))
        else {
            return Ok(());
        };
        let copy = standing.copy()?;
        if let Some(held) = &mut self.held {
            held.put(
                row,
                HeldRow {
                    row: copy,
                    number_of_its_change,
                },
            );
        }
        Ok(())
    }

    fn row_to_read(&self, row: u16) -> Option<(&Row, u64)> {
        match self.held.as_ref().and_then(|held| held.row(row)) {
            Some(held) => Some((&held.row, held.number_of_its_change)),
            None => Some((self.row(row)?, self.number_of_the_change_of(row)?)),
        }
    }

    pub fn rows_to_read(
        &self,
        is_asked_for: impl Fn(u64) -> bool,
    ) -> Result<Vec<ReadRow>, TryReserveError> {
        let asked = || {
            (0..)
                .map_while(|place| Some((place, self.row_to_read(place)?)))
                .filter(|(_, (_, change))| is_asked_for(*change))
        };
        let mut rows = Vec::new();
        rows.try_reserve_exact(asked().count())?;
        for (place, (row, _)) in asked() {
            rows.push(ReadRow {
                place,
                row: row.copy()?,
            });
        }
        Ok(rows)
    }

    pub fn rows(&self) -> impl Iterator<Item = &Row> {
        self.rows
            .iter()
            .chain(self.held.iter().flat_map(HeldRows::rows))
    }

    pub fn set_the_end_of(&mut self, row: u16, end: End) {
        if self
            .row(row)
            .is_some_and(|row| row.ends_softly() != (end != End::Hard))
        {
            self.count_a_row_as_changed(row);
        }
        if let Some(row) = self.row_that_was_counted(row) {
            row.set_the_end(end);
        }
    }

    pub fn row_of_the_prompt(&self) -> Option<u16> {
        self.row_of_the_prompt
    }

    pub fn note_the_prompt(&mut self, row: Option<u16>) {
        self.row_of_the_prompt = row;
        self.rows_of_the_prompt_above = 0;
    }

    pub fn rows_of_the_prompt_above(&self) -> u32 {
        self.rows_of_the_prompt_above
    }

    pub fn note_the_rows_of_the_prompt_above(&mut self, rows: u32) {
        self.rows_of_the_prompt_above = rows;
    }

    pub fn count_the_rows_of_the_prompt_that_leave(&mut self, count: u16) {
        let rows = self
            .row_of_the_prompt
            .map_or(0, |row| count.saturating_sub(row));
        self.rows_of_the_prompt_above = self
            .rows_of_the_prompt_above
            .saturating_add(u32::from(rows));
    }

    fn row_of_the_prompt_in(&self, region: Span) -> Option<u16> {
        self.row_of_the_prompt
            .filter(|row| region.holds(*row) && self.rows_of_the_prompt_above == 0)
    }

    pub fn move_up(&mut self, region: Span, count: u16) {
        self.count_as_changed(region);
        if let Some(order) = self.order.get_mut(region.indexes()) {
            order.rotate_left(usize::from(count).min(order.len()));
        }
        if let Some(row) = self.row_of_the_prompt.filter(|row| region.holds(*row)) {
            self.row_of_the_prompt = Some(row.saturating_sub(count).max(region.first));
        }
    }

    pub fn move_down(&mut self, region: Span, count: u16) {
        self.count_as_changed(region);
        if let Some(order) = self.order.get_mut(region.indexes()) {
            order.rotate_right(usize::from(count).min(order.len()));
        }
        if let Some(row) = self.row_of_the_prompt_in(region) {
            self.row_of_the_prompt =
                Some(row.saturating_add(count)).filter(|row| region.holds(*row));
        }
    }

    pub fn clear(&mut self, rows: Span, empty: Cell) {
        for row in rows.numbers() {
            if let Some(row) = self.row_mut(row) {
                row.clear(empty);
            }
        }
    }

    pub fn rows_that_leave(&self, size: Size, row_of_the_cursor: u16) -> u16 {
        let last_in_use = self
            .last_row_above(u16::MAX, |row| row.has_text_when_cut_to(size.columns))
            .max(row_of_the_cursor);
        (last_in_use + 1).saturating_sub(size.rows)
    }

    pub fn last_row_with_text_above(&self, end: u16) -> u16 {
        self.last_row_above(end, |row| !row.is_empty())
    }

    fn last_row_above(&self, end: u16, is_wanted: impl Fn(&Row) -> bool) -> u16 {
        self.order
            .iter()
            .take(usize::from(end))
            .rposition(|place| self.rows.get(usize::from(*place)).is_some_and(&is_wanted))
            .and_then(|row| u16::try_from(row).ok())
            .unwrap_or(0)
    }
}
