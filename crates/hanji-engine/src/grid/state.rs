use super::Grid;
use crate::held_rows::{HeldRow, HeldRows};
use crate::refusal::Refusal;
use crate::row::Row;
use crate::size::Size;
use crate::state::{PartOfTheState, StateWriter, demand, when_it_is_there};

impl Grid {
    pub fn write_to(&self, state: &mut StateWriter) {
        self.row_of_the_prompt.write_to(state);
        if self.row_of_the_prompt.is_some() {
            self.rows_of_the_prompt_above.write_to(state);
        }
        for (place, change) in self.order.iter().zip(&self.changes) {
            change.write_to(state);
            if let Some(row) = self.rows.get(usize::from(*place)) {
                row.write_to(state);
            }
        }
        self.held.is_some().write_to(state);
        if let Some(held) = &self.held {
            for place in (0..).take(self.rows.len()) {
                write_a_held_row(held.row(place), state);
            }
        }
    }

    pub fn read_from(state: &mut &[u8], size: Size) -> Result<Self, Refusal> {
        let row_of_the_prompt = Option::read_from(state)?;
        demand(row_of_the_prompt.is_none_or(|row| row < size.rows))?;
        let rows_of_the_prompt_above = if row_of_the_prompt.is_some() {
            u32::read_from(state)?
        } else {
            0
        };
        demand(rows_of_the_prompt_above == 0 || row_of_the_prompt == Some(0))?;
        let mut grid = Self {
            row_of_the_prompt,
            rows_of_the_prompt_above,
            ..Self::without_rows(size)?
        };
        for place in 0..size.rows {
            grid.order.push(place);
            grid.changes.push(u64::read_from(state)?);
            grid.rows.push(Row::read_from(state, size.columns)?);
        }
        grid.held = when_it_is_there(state, |state| held_rows_in(state, size))?;
        Ok(grid)
    }

    pub fn every_change_came_by(&self, number: u64) -> bool {
        self.changes
            .iter()
            .chain(self.held.iter().flat_map(HeldRows::changes))
            .all(|change| *change <= number)
    }
}

fn write_a_held_row(held: Option<&HeldRow>, state: &mut StateWriter) {
    held.is_some().write_to(state);
    if let Some(held) = held {
        held.number_of_its_change.write_to(state);
        held.row.write_to(state);
    }
}

fn held_rows_in(state: &mut &[u8], size: Size) -> Result<HeldRows, Refusal> {
    let mut rows = HeldRows::new(usize::from(size.rows))?;
    for place in 0..size.rows {
        let held = when_it_is_there(state, |state| {
            Ok(HeldRow {
                number_of_its_change: u64::read_from(state)?,
                row: Row::read_from(state, size.columns)?,
            })
        })?;
        if let Some(held) = held {
            rows.put(place, held);
        }
    }
    Ok(rows)
}
