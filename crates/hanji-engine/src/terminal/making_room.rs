use super::{Row, Span, Terminal};
use crate::grid::Grid;
use crate::refusal::Refusal;
use crate::row::End;

impl Terminal {
    pub(super) fn with_room<Answer>(
        &mut self,
        mut ask: impl FnMut(&mut Self) -> Result<Answer, Refusal>,
    ) -> Option<Answer> {
        loop {
            match ask(self) {
                Ok(answer) => return Some(answer),
                Err(Refusal::NotTaken) => return None,
                Err(Refusal::NoMemory(_)) => {
                    self.lacked_memory = true;
                    if !self.history.give_room() {
                        return None;
                    }
                    self.looks.note_that_a_look_may_be_unused();
                }
            }
        }
    }

    pub(super) fn grid_to_change(&mut self, rows: Span) -> &mut Grid {
        let is_put_aside = !self.screen().grid.is_held()
            || self
                .with_room(|terminal| Ok(terminal.screen_mut().grid.put_aside(rows)?))
                .is_some();
        let grid = &mut self.screen_mut().grid;
        if !is_put_aside {
            grid.end_the_hold();
        }
        grid
    }

    pub(super) fn row_to_change(&mut self, row: u16) -> Option<&mut Row> {
        self.grid_to_change(only(row)).row_mut(row)
    }

    pub(super) fn set_the_end_of_the_row(&mut self, row: u16, end: End) {
        let changes = self
            .row(row)
            .is_some_and(|row| row.ends_softly() != (end != End::Hard));
        let grid = if changes {
            self.grid_to_change(only(row))
        } else {
            &mut self.screen_mut().grid
        };
        grid.set_the_end_of(row, end);
    }
}

fn only(row: u16) -> Span {
    Span {
        first: row,
        end: row.saturating_add(1),
    }
}
