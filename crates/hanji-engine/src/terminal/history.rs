use std::ops::Range;

use crate::row::End;

use super::{Failure, Numbering, Picture, ReadHistory, Row, ScreenInUse, Terminal};

impl Terminal {
    pub(super) fn give_the_first_rows_to_the_history(&mut self, count: u16) {
        for row in 0..count {
            let Some(row) = self.main.grid.row(row) else {
                return;
            };
            if self.history.take(row, &mut self.looks).is_err() {
                self.lacked_memory = true;
                self.looks.note_that_a_look_may_be_unused();
            }
            self.lacked_memory |= self.history.gave_lines_for_want_of_memory();
        }
        self.main
            .grid
            .count_the_rows_of_the_prompt_that_leave(count);
        self.looks.note_that_looks_went_to_the_history();
    }

    pub(super) fn give_a_row_to_the_history(&mut self, row: &Row) {
        self.lacked_memory |= self.history.take(row, &mut self.looks).is_err();
        self.lacked_memory |= self.history.gave_lines_for_want_of_memory();
    }

    pub(super) fn clear_the_history(&mut self) {
        if self.in_use == ScreenInUse::Main {
            self.history.clear();
            self.main.grid.note_the_rows_of_the_prompt_above(0);
            self.looks.note_that_a_look_may_be_unused();
        }
    }

    #[must_use]
    pub fn count_of_rows_of_the_history(&self) -> usize {
        self.history.count_of_rows()
    }

    #[must_use]
    pub fn count_of_lines_of_the_history(&self) -> usize {
        self.history.count_of_lines()
    }

    #[must_use]
    pub fn bytes_of_the_history(&self) -> usize {
        self.history.bytes()
    }

    pub fn rows_of_the_history(&self, first: usize, count: usize) -> Result<Vec<Row>, Failure> {
        self.history
            .rows_from(first, count)
            .map_err(Failure::NoMemory)
    }

    pub(super) fn number_of_the_oldest_row_beside(&self, picture: &Picture) -> u64 {
        let end = picture.end_of_the_history;
        if self.history.numbering() == picture.numbering {
            self.history.number_of_the_oldest_row().min(end)
        } else {
            end
        }
    }

    pub fn read_the_history(
        &self,
        numbering: Numbering,
        asked: &Range<u64>,
    ) -> Result<ReadHistory, Failure> {
        let picture = self.picture_to_read();
        if numbering != picture.numbering {
            return Err(Failure::HistoryChanged(picture.numbering));
        }
        let end = picture.end_of_the_history;
        let oldest = self.number_of_the_oldest_row_beside(&picture);
        let first = asked.start.clamp(oldest, end);
        let last = asked.end.clamp(first, end);
        let mut rows = self
            .history
            .rows_from(count_between(oldest, first), count_between(first, last))
            .map_err(Failure::NoMemory)?;
        if last == end
            && let Some(row) = rows.last_mut()
        {
            row.set_the_end(if picture.last_row_of_the_history_goes_on {
                End::Soft
            } else {
                End::Hard
            });
        }
        Ok(ReadHistory {
            numbering,
            number_of_the_oldest_row: oldest,
            count_of_rows: end - oldest,
            number_of_the_first_row: first,
            rows,
        })
    }
}

fn count_between(first: u64, end: u64) -> usize {
    usize::try_from(end - first).unwrap_or(usize::MAX)
}
