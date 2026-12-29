use std::mem;

use hanji_engine::terminal::{Cell, Kind, Place, ScreenInUse, Size, Terminal};

use crate::engine_side::{ends_softly, is_empty};
use crate::failure::Failure;
use crate::reference_side::Reference;
use crate::report::Row;

const TOP: Place = Place { row: 0, column: 0 };

#[derive(Debug, Default)]
struct LastLook {
    rows: usize,
    size: Option<Size>,
    joined_empty_row: Option<usize>,
    kind_at_the_top: Option<Kind>,
    last_row_goes_on: bool,
    has_a_gap_before_a_narrower_character: bool,
}

#[derive(Debug, Default)]
pub struct HistoryWatch {
    before: LastLook,
    rows_that_part_the_lines: Vec<Row>,
    a_line_inside_the_history_can_be_joined: bool,
    a_gap_has_its_look_in_the_engine_alone: bool,
}

impl HistoryWatch {
    #[must_use]
    pub fn row_of_what_comes_back(&self) -> Option<Row> {
        self.a_gap_has_its_look_in_the_engine_alone
            .then_some(Row::LookOfAGapAtAChangeOfTheSize)
    }

    #[must_use]
    pub fn row_that_can_part_the_lines(&self) -> Option<Row> {
        self.a_line_inside_the_history_can_be_joined
            .then_some(Row::RowWithoutItsContinuation)
    }

    #[must_use]
    pub fn row_that_parts_the_lines(&self) -> Option<Row> {
        if self.before.joined_empty_row.is_some() {
            return Some(Row::RowWithoutItsContinuation);
        }
        if self.before.has_a_gap_before_a_narrower_character {
            return Some(Row::GapBeforeANarrowerCharacter);
        }
        [
            Row::RowWithoutItsContinuation,
            Row::BackgroundOfAnEmptyCell,
            Row::GapBeforeANarrowerCharacter,
        ]
        .into_iter()
        .find(|row| self.rows_that_part_the_lines.contains(row))
    }

    fn part_the_lines_at(&mut self, row: Row) {
        if !self.rows_that_part_the_lines.contains(&row) {
            self.rows_that_part_the_lines.push(row);
        }
    }

    pub fn follow(&mut self, engine: &Terminal, reference: &Reference) -> Result<(), Failure> {
        if engine.screen_in_use() == ScreenInUse::Alternate {
            return Ok(());
        }
        let rows = reference.count_of_rows_of_the_history()?;
        let rows_that_left = rows.saturating_sub(self.before.rows);
        let kind_at_the_top = engine.cell(TOP).map(|cell| cell.kind);
        let got_narrower_at_the_top = rows_that_left == 0
            && self.before.kind_at_the_top == Some(Kind::FirstOfTwo)
            && kind_at_the_top == Some(Kind::OneCell);
        let last_row_goes_on = engine.last_row_of_the_history_goes_on();
        let changed_its_size = self.before.size != Some(engine.size());
        let an_empty_row_left = self
            .before
            .joined_empty_row
            .is_some_and(|row| row < rows_that_left);
        if an_empty_row_left || !last_row_goes_on && reference.last_row_of_the_history_goes_on()? {
            self.part_the_lines_at(Row::RowWithoutItsContinuation);
        }
        let such_a_gap_left =
            rows_that_left > 0 && self.before.has_a_gap_before_a_narrower_character;
        if such_a_gap_left || got_narrower_at_the_top && has_a_gap_at_the_end_of_the_history(engine)
        {
            self.part_the_lines_at(Row::GapBeforeANarrowerCharacter);
        }
        if self.before.last_row_goes_on
            && !last_row_goes_on
            && reference.last_row_of_the_history_ends_with_the_background_of_a_look()?
        {
            self.part_the_lines_at(Row::BackgroundOfAnEmptyCell);
        }
        let is_without_its_wide_character = if last_row_goes_on {
            kind_at_the_top != Some(Kind::FirstOfTwo)
        } else {
            self.before.last_row_goes_on
        };
        if is_without_its_wide_character {
            self.a_gap_has_its_look_in_the_engine_alone |=
                ends_with_a_look_in_the_engine_alone(engine, reference)?;
        }
        let first_row_to_look_at = if changed_its_size {
            Some(0)
        } else {
            let more_than_the_last_row_changed = rows_that_left > 1
                || self.before.last_row_goes_on && (rows_that_left > 0 || !last_row_goes_on);
            more_than_the_last_row_changed.then(|| self.before.rows.saturating_sub(2))
        };
        if let Some(first) = first_row_to_look_at {
            self.a_line_inside_the_history_can_be_joined |=
                holds_a_line_that_can_be_joined(first, engine, reference)?;
        }
        if rows == 0 && self.before.rows > 0 && !changed_its_size {
            *self = Self::default();
        }
        self.before = LastLook {
            rows,
            size: Some(engine.size()),
            joined_empty_row: empty_row_that_is_joined(engine, reference)?,
            kind_at_the_top,
            last_row_goes_on,
            has_a_gap_before_a_narrower_character: has_a_gap_before_a_narrower_character(
                engine, reference,
            )?,
        };
        Ok(())
    }
}

fn holds_a_line_that_can_be_joined(
    first: usize,
    engine: &Terminal,
    reference: &Reference,
) -> Result<bool, Failure> {
    let count = engine.count_of_rows_of_the_history();
    if count != reference.count_of_rows_of_the_history()? {
        return holds_a_line_that_ends_in_an_empty_row(first, reference);
    }
    let rows = engine
        .rows_of_the_history(first, count.saturating_sub(first))
        .map_err(Failure::Engine)?;
    let mut goes_on = false;
    for (index, row) in (first..).zip(&rows) {
        if !row.ends_softly() {
            let is_an_empty_end =
                goes_on && row.cells().iter().all(|cell| cell.kind() == Kind::Empty);
            if is_an_empty_end || reference.row_of_the_history_goes_on(index)? {
                return Ok(true);
            }
        }
        goes_on = row.ends_softly();
    }
    Ok(false)
}

fn holds_a_line_that_ends_in_an_empty_row(
    first: usize,
    reference: &Reference,
) -> Result<bool, Failure> {
    let mut goes_on = false;
    for row in first..reference.count_of_rows_of_the_history()? {
        let was_going_on = mem::replace(&mut goes_on, reference.row_of_the_history_goes_on(row)?);
        if was_going_on && !goes_on && reference.row_of_the_history_is_empty(row)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn has_a_gap_before_a_narrower_character(
    engine: &Terminal,
    reference: &Reference,
) -> Result<bool, Failure> {
    for row in 1..engine.size().rows {
        let above = row - 1;
        let begins_with_a_wide_character = engine
            .cell(Place { row, column: 0 })
            .is_some_and(|cell| cell.kind == Kind::FirstOfTwo);
        if !begins_with_a_wide_character
            && ends_softly(engine, above)
            && reference.ends_with_a_gap_before_a_wide_character(above)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn has_a_gap_at_the_end_of_the_history(engine: &Terminal) -> bool {
    engine.last_row_of_the_history_goes_on()
        && end_of_the_history(engine).is_some_and(|cell| cell.kind() == Kind::Empty)
}

fn ends_with_a_look_in_the_engine_alone(
    engine: &Terminal,
    reference: &Reference,
) -> Result<bool, Failure> {
    let here = end_of_the_history(engine).filter(|cell| cell.kind() == Kind::Empty);
    let there = reference.end_of_the_history()?;
    Ok(here
        .zip(there)
        .is_some_and(|(here, there)| engine.look(here.look()) != there.look))
}

fn end_of_the_history(engine: &Terminal) -> Option<Cell> {
    let last = engine.count_of_rows_of_the_history().checked_sub(1)?;
    let rows = engine.rows_of_the_history(last, 1).ok()?;
    rows.first().and_then(|row| row.cells().last()).copied()
}

fn empty_row_that_is_joined(
    engine: &Terminal,
    reference: &Reference,
) -> Result<Option<usize>, Failure> {
    for row in 0..engine.size().rows {
        if is_empty(engine, row)
            && !ends_softly(engine, row)
            && reference.row_continues_the_one_above(row)?
        {
            return Ok(Some(usize::from(row)));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::HistoryWatch;
    use crate::reference_side::Reference;
    use crate::report::Row;
    use hanji_engine::terminal::{Size, Terminal};

    #[test]
    fn a_look_of_a_gap_comes_back_once_a_narrower_character_took_the_first_place() {
        let size = Size {
            columns: 3,
            rows: 1,
        };
        let mut engine = Terminal::new(size).unwrap();
        let mut reference = Reference::new(size).unwrap();
        let mut watch = HistoryWatch::default();
        engine.take("ab\x1B[1m\u{D55C}".as_bytes());
        reference.take("ab\u{D55C}".as_bytes());
        watch.follow(&engine, &reference).unwrap();
        assert_eq!(watch.row_of_what_comes_back(), None);
        engine.take(b"\rx");
        reference.take(b"\rx");
        watch.follow(&engine, &reference).unwrap();
        assert_eq!(
            watch.row_of_what_comes_back(),
            Some(Row::LookOfAGapAtAChangeOfTheSize)
        );
    }
}
