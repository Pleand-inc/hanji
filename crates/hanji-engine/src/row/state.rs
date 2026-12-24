use super::Row;
use crate::cell::{Cell, Kind, sum_of_the_further_points};
use crate::link_table::{LinkNumber, LinkTable};
use crate::look_table::LookTable;
use crate::refusal::Refusal;
use crate::state::{PartOfTheState, StateWriter, demand, when_it_is_there};

const NO_LINK: u64 = 0;

impl Row {
    pub(crate) fn write_to(&self, state: &mut StateWriter) {
        self.ends_softly.write_to(state);
        (self.ends_softly && self.last_cell_is_of_the_line).write_to(state);
        let count = self.count_of_cells_before_the_blank_ones();
        count.write_to(state);
        for cell in self.cells.iter().take(usize::from(count)) {
            cell.write_to(state);
        }
        for point in &self.further_points {
            point.write_to(state);
        }
        let has_a_link = self.links.iter().any(Option::is_some);
        has_a_link.write_to(state);
        if has_a_link {
            for link in self.links.iter().take(usize::from(count)) {
                link.map_or(NO_LINK, LinkNumber::number).write_to(state);
            }
        }
    }

    pub(crate) fn read_from(state: &mut &[u8], columns: u16) -> Result<Self, Refusal> {
        let ends_softly = bool::read_from(state)?;
        let last_cell_is_of_the_line = bool::read_from(state)?;
        demand(ends_softly || !last_cell_is_of_the_line)?;
        let count = u16::read_from(state)?;
        demand(count <= columns)?;
        let mut row = Self {
            end_of_the_written_cells: count,
            ends_softly,
            last_cell_is_of_the_line,
            ..Self::new(columns)?
        };
        for cell in row.cells.iter_mut().take(usize::from(count)) {
            *cell = Cell::read_from(state)?;
        }
        row.read_the_further_points(state)?;
        when_it_is_there(state, |state| row.read_the_links(state, count))?;
        demand(row.has_whole_characters())?;
        Ok(row)
    }

    fn read_the_further_points(&mut self, state: &mut &[u8]) -> Result<(), Refusal> {
        let count = sum_of_the_further_points(&self.cells);
        self.end_of_the_further_points = self.columns();
        self.further_points.try_reserve_exact(count)?;
        for _ in 0..count {
            let point = char::read_from(state)?;
            demand(!point.is_control())?;
            self.further_points.push(point);
        }
        Ok(())
    }

    fn read_the_links(&mut self, state: &mut &[u8], count: u16) -> Result<(), Refusal> {
        self.links.try_reserve_exact(self.cells.len())?;
        self.links.resize(self.cells.len(), None);
        for link in self.links.iter_mut().take(usize::from(count)) {
            *link = LinkNumber::of(u64::read_from(state)?);
        }
        Ok(())
    }

    fn has_whole_characters(&self) -> bool {
        (0..self.columns()).all(|column| match self.cell(column).map(Cell::kind) {
            Some(Kind::FirstOfTwo) => {
                self.is_a_second_half(column + 1)
                    && self.link_at(column + 1) == self.link_at(column)
            }
            Some(Kind::SecondOfTwo) => column.checked_sub(1).is_some_and(|before| {
                self.cell(before)
                    .is_some_and(|cell| cell.kind() == Kind::FirstOfTwo)
            }),
            Some(Kind::Empty) => self.link_at(column).is_none(),
            Some(Kind::OneCell) | None => true,
        })
    }

    pub(crate) fn names_only(&self, looks: &LookTable, links: &LinkTable) -> bool {
        self.cells.iter().all(|cell| looks.holds(cell.look()))
            && self
                .links
                .iter()
                .flatten()
                .all(|link| links.has_begun(*link))
    }
}
