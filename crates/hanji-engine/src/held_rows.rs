use std::collections::TryReserveError;

use crate::row::Row;

#[derive(Debug)]
pub struct HeldRow {
    pub row: Row,
    pub number_of_its_change: u64,
}

#[derive(Debug)]
pub struct HeldRows {
    rows: Vec<Option<HeldRow>>,
}

impl HeldRows {
    pub fn new(count: usize) -> Result<Self, TryReserveError> {
        let mut rows = Vec::new();
        rows.try_reserve_exact(count)?;
        rows.resize_with(count, || None);
        Ok(Self { rows })
    }

    pub fn put(&mut self, place: u16, row: HeldRow) {
        if let Some(held) = self.rows.get_mut(usize::from(place)) {
            *held = Some(row);
        }
    }

    pub fn row(&self, place: u16) -> Option<&HeldRow> {
        self.rows.get(usize::from(place))?.as_ref()
    }

    pub fn changes(&self) -> impl Iterator<Item = &u64> {
        self.rows
            .iter()
            .flatten()
            .map(|held| &held.number_of_its_change)
    }

    pub fn rows(&self) -> impl Iterator<Item = &Row> {
        self.rows.iter().flatten().map(|held| &held.row)
    }
}
