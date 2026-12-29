use std::mem;

use hanji_engine::terminal::{Cell, Kind, Place, ScreenInUse, Size, Terminal};

use super::{Rewriting, rewriting_beside_the_cursor};
use crate::engine_side::{CursorInItsLine, copy_of, ends_softly, is_empty};
use crate::failure::Failure;
use crate::moment::{Moment, Standing, UseOfTheAlternateScreen};
use crate::reference_side::Reference;
use crate::report::Row;
use crate::rewriting::wrap_made_pending_again;

pub const FIRST_PLACE: Place = Place { row: 0, column: 0 };
pub const SAVING_OF_THE_CURSOR: &[u8] = b"\x1B7";
const RESTORING_OF_THE_CURSOR: &[u8] = b"\x1B8";
const SAVING_OF_THE_SECOND_PLACE_FROM_THE_FIRST: &[u8] = b"\x1B[?6l\x1B[1;2H\x1B7\x1B[H";
const SWITCH_BACK_WITH_THE_CURSOR_SAVED_AND_THE_PROMPT_KEPT: &[u8] =
    b"\x1B[?47l\x1B7\x1B]133;C\x1B\\";

pub fn move_the_cursor_to_that_of(
    engine: &mut Terminal,
    reference: &mut Reference,
    moment: &mut Moment,
) {
    let cursor = engine.cursor();
    let after = moment.after;
    let wrap = wrap_made_pending_again(moment, &after);
    let moved = rewriting_beside_the_cursor(
        engine,
        moment,
        Rewriting {
            written: String::new(),
            cursor,
            wrap,
        },
    );
    reference.take(moved.as_bytes());
    if moment.restores_the_cursor() {
        reference.take(SAVING_OF_THE_CURSOR);
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CursorsBehindTheText {
    cells_to_the_cursor: Option<u16>,
    cells_to_the_saved_cursor: Option<u16>,
    the_columns_changed_under_the_alternate_screen: bool,
}

impl CursorsBehindTheText {
    #[must_use]
    pub fn after(self, engine: &Terminal, moment: &Moment) -> Self {
        let mut next = self;
        if moment.after.screen == ScreenInUse::Alternate {
            next.the_columns_changed_under_the_alternate_screen |= moment.changes_the_columns();
        } else {
            next.cells_to_the_cursor = cells_behind_the_text(engine);
            if moment.changes_the_columns() {
                next.cells_to_the_saved_cursor = None;
            }
        }
        let saves_that_of_the_main_screen =
            moment.saves_the_cursor() && moment.before.screen == ScreenInUse::Main;
        if saves_that_of_the_main_screen {
            next.cells_to_the_saved_cursor = next.cells_to_the_cursor;
        }
        if moment.enters_the_alternate_screen() {
            next.the_columns_changed_under_the_alternate_screen = false;
        }
        next
    }

    #[must_use]
    pub fn cells_to_the_saved_cursor(self, moment: &Moment) -> Option<u16> {
        self.cells_to_the_saved_cursor
            .filter(|_| self.are_kept_at_the_switch_back(moment))
    }

    fn cells_to_the_cursor(self, moment: &Moment) -> Option<u16> {
        if moment.restores_the_cursor() {
            self.cells_to_the_saved_cursor(moment)
        } else {
            self.cells_to_the_cursor
                .filter(|_| self.are_kept_at_the_switch_back(moment))
        }
    }

    #[must_use]
    pub fn are_kept_at_the_switch_back(self, moment: &Moment) -> bool {
        self.the_columns_changed_under_the_alternate_screen && moment.leaves_the_alternate_screen()
    }
}

pub fn keep_the_cell_of_the_cursor_left_behind(
    engine: &mut Terminal,
    reference: &mut Reference,
    moment: &mut Moment,
) -> Result<bool, Failure> {
    let cells = moment.cursors_behind_the_text.cells_to_the_cursor(moment);
    let is_kept_by_the_engine_alone = cells.is_some()
        && cells == cells_behind_the_text(engine)
        && !has_a_wrap_pending_on_a_character(&moment.after)
        && (engine.cursor(), engine.is_a_wrap_pending())
            != (reference.cursor()?, reference.is_a_wrap_pending()?);
    if is_kept_by_the_engine_alone {
        move_the_cursor_to_that_of(engine, reference, moment);
    }
    Ok(is_kept_by_the_engine_alone)
}

pub fn has_a_wrap_pending_on_a_character(standing: &Standing) -> bool {
    standing.is_a_wrap_pending && standing.before_the_cursor.is_some()
}

pub fn cells_behind_the_text(engine: &Terminal) -> Option<u16> {
    let cursor = engine.cursor();
    let mut row = cursor.row;
    while is_empty(engine, row)
        && let Some(above) = row
            .checked_sub(1)
            .filter(|above| ends_softly(engine, *above))
    {
        row = above;
    }
    let begins_in_the_history =
        row == 0 && is_empty(engine, row) && engine.last_row_of_the_history_goes_on();
    let (rows_between, columns_with_text) = if begins_in_the_history {
        let (rows_above, columns) = end_of_the_text_in_the_history(engine)?;
        (cursor.row.checked_add(rows_above)?, columns)
    } else {
        let columns = columns_up_to_the_end_of_the_text(engine.row(row)?.cells());
        (cursor.row.checked_sub(row)?, columns)
    };
    rows_between
        .checked_mul(engine.size().columns)?
        .checked_add(cursor.column)?
        .checked_add(u16::from(engine.is_a_wrap_pending()))?
        .checked_sub(columns_with_text)
}

fn columns_up_to_the_end_of_the_text(cells: &[Cell]) -> u16 {
    cells
        .iter()
        .zip(1_u16..)
        .filter(|(cell, _)| cell.kind() != Kind::Empty)
        .map(|(_, column)| column)
        .last()
        .unwrap_or(0)
}

fn end_of_the_text_in_the_history(engine: &Terminal) -> Option<(u16, u16)> {
    let count = engine.count_of_rows_of_the_history();
    let mut first_of_the_line = None;
    for (index, rows_above) in (0..count).rev().zip(1_u16..) {
        let rows = engine.rows_of_the_history(index, 1).ok()?;
        let row = rows.first().filter(|row| row.ends_softly());
        let Some(row) = row else {
            break;
        };
        let columns = columns_up_to_the_end_of_the_text(row.cells());
        first_of_the_line = Some((rows_above, columns));
        if columns > 0 {
            break;
        }
    }
    first_of_the_line
}

#[derive(Debug, Default)]
pub struct MainScreenUnderTheAlternate {
    main_screen: Option<Terminal>,
    cursor_at_the_switch: Option<CursorInItsLine>,
    count_of_sizes: usize,
    row_that_applies: Option<Row>,
    row_before_the_last_size: Option<Row>,
    left_from_the_first_place: bool,
    left_from_the_first_place_before_the_last_size: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum Leaving {
    AtOnce(Row),
    AfterItWasFollowed(Row),
}

impl Leaving {
    #[must_use]
    pub fn row(self) -> Row {
        match self {
            Self::AtOnce(row) | Self::AfterItWasFollowed(row) => row,
        }
    }
}

impl MainScreenUnderTheAlternate {
    pub fn at_the_switch_from_it(engine: &Terminal) -> Result<Self, Failure> {
        let mut main_screen = copy_of(engine)?;
        main_screen.take(SWITCH_BACK_WITH_THE_CURSOR_SAVED_AND_THE_PROMPT_KEPT);
        Ok(Self {
            cursor_at_the_switch: Some(CursorInItsLine::of(&main_screen)),
            main_screen: Some(main_screen),
            ..Self::default()
        })
    }

    #[must_use]
    pub fn main_screen(&self) -> Option<&Terminal> {
        self.main_screen.as_ref()
    }

    #[must_use]
    pub fn cursor_at_the_switch(&self) -> Option<CursorInItsLine> {
        self.cursor_at_the_switch
    }

    pub fn change_the_size(&mut self, size: Size) -> Result<(), Failure> {
        let Some(main_screen) = &mut self.main_screen else {
            return Ok(());
        };
        self.row_before_the_last_size = self.row_that_applies;
        self.left_from_the_first_place_before_the_last_size = self.left_from_the_first_place;
        self.count_of_sizes += 1;
        let stood_in_the_first_place = main_screen.cursor() == FIRST_PLACE;
        if stood_in_the_first_place {
            self.left_from_the_first_place |= the_first_row_leaves_at(size, copy_of(main_screen)?)?;
        }
        main_screen.change_the_size(size).map_err(Failure::Engine)?;
        let can_have_left_in_the_reference =
            !stood_in_the_first_place && main_screen.cursor().row == 0;
        if can_have_left_in_the_reference {
            self.row_that_applies = Some(Row::ColumnOfACursorWhoseRowLeft);
        } else if holds_a_line_that_ends_in_an_empty_row(main_screen) {
            self.row_that_applies
                .get_or_insert(Row::RowWithoutItsContinuation);
        }
        Ok(())
    }

    pub fn leave(&mut self, moment: &Moment) -> Option<Leaving> {
        let left = mem::take(self);
        let restores_an_earlier_cursor = left.count_of_sizes > 1
            && moment.restores_the_cursor()
            && moment.trail.last_use_of_the_alternate_screen
                != UseOfTheAlternateScreen::WithTheCursorSaved;
        left.row_before_the_last_size
            .or(restores_an_earlier_cursor.then_some(Row::ColumnOfACursorWhoseRowLeft))
            .map(Leaving::AtOnce)
            .or(left
                .left_from_the_first_place_before_the_last_size
                .then_some(Leaving::AfterItWasFollowed(Row::RowsAfterAChangeOfTheSize)))
    }
}

fn the_first_row_leaves_at(size: Size, mut engine: Terminal) -> Result<bool, Failure> {
    engine.take(SAVING_OF_THE_SECOND_PLACE_FROM_THE_FIRST);
    engine.change_the_size(size).map_err(Failure::Engine)?;
    engine.take(RESTORING_OF_THE_CURSOR);
    Ok(engine.cursor() == FIRST_PLACE)
}

fn holds_a_line_that_ends_in_an_empty_row(engine: &Terminal) -> bool {
    (1..engine.size().rows).any(|row| {
        is_empty(engine, row) && !ends_softly(engine, row) && ends_softly(engine, row - 1)
    })
}
