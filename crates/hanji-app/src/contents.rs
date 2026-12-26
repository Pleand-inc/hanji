pub mod beyond;
pub mod copying;
pub mod finding;
pub mod row;
mod scan;
mod search;
mod sought;
pub mod text;

use std::collections::BTreeMap;
use std::ops::Range;

use hanji_configuration::description::CursorShape;
use hanji_configuration::pipe::elements::CellPlace;
use hanji_protocol::numbers::{Numbering, RequestNumber, SequenceNumber, Size};
use hanji_protocol::screen::{
    ChangedRow, Cursor, CursorShape as ToldShape, History, Modes, MouseReports, Screen,
    ScreenInUse, SetModes,
};

use crate::contents::row::KeptRow;
use crate::contents::text::{Position, Span};
use crate::drawing::screen::{
    Cursor as DrawnCursor, Dimensions, Screen as DrawnScreen, ScreenInUse as DrawnUse, ScreenPart,
};

const MOST_ROWS_OF_A_READ: u64 = 1_000;

#[must_use]
pub fn modes_that_no_program_set() -> Modes {
    Modes {
        set: SetModes::default(),
        mouse: MouseReports::None,
        level_of_modify_other_keys: 0,
        keyboard_flags: 0,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Heading {
    size: Size,
    in_use: ScreenInUse,
    numbering: Numbering,
    cursor: Cursor,
    modes: Modes,
}

impl Heading {
    fn number_of_the_oldest_row(&self) -> u64 {
        match self.in_use {
            ScreenInUse::Main {
                number_of_the_oldest_row,
                ..
            } => number_of_the_oldest_row,
            ScreenInUse::Alternate => 0,
        }
    }

    fn number_of_the_first_row(&self) -> u64 {
        match self.in_use {
            ScreenInUse::Main {
                number_of_the_first_row,
                ..
            } => number_of_the_first_row,
            ScreenInUse::Alternate => 0,
        }
    }

    fn is_the_main_screen(&self) -> bool {
        match self.in_use {
            ScreenInUse::Main { .. } => true,
            ScreenInUse::Alternate => false,
        }
    }

    fn numbered_as(&self) -> NumberedRows {
        NumberedRows {
            numbering: self.numbering,
            columns: self.size.columns,
            is_the_main_screen: self.is_the_main_screen(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct NumberedRows {
    numbering: Numbering,
    columns: u16,
    is_the_main_screen: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Taken {
    pub sequence: SequenceNumber,
    pub numbers_the_rows_anew: bool,
    pub changed_rows: Vec<u64>,
}

impl Taken {
    #[must_use]
    pub fn changes_a_row_of(&self, span: Span) -> bool {
        self.changed_rows
            .iter()
            .any(|row| span.covers_the_row(*row))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WantedRows {
    pub numbering: Numbering,
    pub first_row: u64,
    pub count: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edge {
    Start,
    End,
}

#[derive(Debug, Default)]
pub struct Contents {
    heading: Option<Heading>,
    sequence: Option<SequenceNumber>,
    rows: Vec<Option<KeptRow>>,
    waiting: Vec<ChangedRow>,
    history: BTreeMap<u64, KeptRow>,
    number_of_the_oldest_row: u64,
    first_row_of_the_view: Option<u64>,
    holds_the_view_at_new_output: bool,
    looked_at: Range<u64>,
    asked: Option<(RequestNumber, WantedRows)>,
    rests_until_the_view_moves: bool,
}

impl Contents {
    #[must_use]
    pub fn since(&self) -> Option<SequenceNumber> {
        self.sequence
    }

    #[must_use]
    pub fn modes(&self) -> Modes {
        self.heading
            .map_or_else(modes_that_no_program_set, |heading| heading.modes)
    }

    #[must_use]
    pub fn size(&self) -> Option<Size> {
        self.heading.map(|heading| heading.size)
    }

    #[must_use]
    pub fn numbering(&self) -> Option<Numbering> {
        self.heading.map(|heading| heading.numbering)
    }

    #[must_use]
    pub fn is_the_main_screen(&self) -> bool {
        self.heading
            .is_some_and(|heading| heading.is_the_main_screen())
    }

    #[must_use]
    pub fn is_in_the_history(&self) -> bool {
        self.first_row_of_the_view.is_some()
    }

    fn number_of_the_first_row(&self) -> u64 {
        self.heading
            .map_or(0, |heading| heading.number_of_the_first_row())
    }

    fn count_of_rows(&self) -> u64 {
        self.heading
            .map_or(0, |heading| u64::from(heading.size.rows))
    }

    #[must_use]
    pub fn first_row_in_view(&self) -> u64 {
        self.first_row_of_the_view
            .unwrap_or_else(|| self.number_of_the_first_row())
    }

    #[must_use]
    pub fn position_of(&self, place: CellPlace) -> Position {
        Position {
            row: self.first_row_in_view() + u64::from(place.row),
            column: place.column,
        }
    }

    #[must_use]
    pub fn row(&self, number: u64) -> Option<&KeptRow> {
        match number.checked_sub(self.number_of_the_first_row()) {
            Some(place) => self.rows.get(usize::try_from(place).ok()?)?.as_ref(),
            None => self.history.get(&number),
        }
    }

    pub fn numbered_rows(&self) -> impl Iterator<Item = (u64, &KeptRow)> {
        let of_the_history = self.history.iter().map(|(number, row)| (*number, row));
        of_the_history.chain(self.rows_of_the_screen())
    }

    fn rows_of_the_screen(&self) -> impl Iterator<Item = (u64, &KeptRow)> {
        (self.number_of_the_first_row()..)
            .zip(&self.rows)
            .filter_map(|(number, row)| Some((number, row.as_ref()?)))
    }

    fn numbered_as(&self) -> Option<NumberedRows> {
        self.heading.map(|heading| heading.numbered_as())
    }

    #[must_use]
    pub fn rows_in_view(&self) -> Range<u64> {
        let first = self.first_row_in_view();
        first..first + self.count_of_rows()
    }

    #[must_use]
    pub fn count_of_kept_rows(&self) -> usize {
        self.rows.iter().flatten().count() + self.history.len()
    }

    pub fn take(&mut self, screen: Screen) -> Option<Taken> {
        self.waiting.extend(screen.rows);
        if screen.more_follows {
            return None;
        }
        let heading = Heading {
            size: screen.size,
            in_use: screen.in_use,
            numbering: screen.numbering,
            cursor: screen.cursor,
            modes: screen.modes,
        };
        let numbers_the_rows_anew = self
            .heading
            .is_some_and(|before| before.numbered_as() != heading.numbered_as());
        if numbers_the_rows_anew {
            self.forget_the_rows_but_the_last();
            self.first_row_of_the_view = None;
        }
        let first = heading.number_of_the_first_row();
        if !numbers_the_rows_anew {
            self.hold_the_view_before(first);
        }
        let came = std::mem::take(&mut self.waiting);
        let came: Vec<(u16, KeptRow)> = came
            .iter()
            .map(|changed| (changed.place, KeptRow::of(&changed.row)))
            .collect();
        let changed_rows = came
            .iter()
            .map(|(place, row)| (first + u64::from(*place), row))
            .filter(|(number, row)| self.row(*number).is_some_and(|before| before != *row))
            .map(|(number, _)| number)
            .collect();
        self.keep_the_rows_that_leave_the_screen(first);
        self.rows.resize(usize::from(heading.size.rows), None);
        for (place, row) in came {
            if let Some(kept) = self.rows.get_mut(usize::from(place)) {
                *kept = Some(row);
            }
        }
        self.heading = Some(heading);
        self.sequence = Some(screen.sequence);
        self.keep_the_rows_from(heading.number_of_the_oldest_row());
        Some(Taken {
            sequence: screen.sequence,
            numbers_the_rows_anew,
            changed_rows,
        })
    }

    pub fn hold_the_view_at_new_output(&mut self, holds: bool) {
        self.holds_the_view_at_new_output = holds;
    }

    fn hold_the_view_before(&mut self, first: u64) {
        let before = self.number_of_the_first_row();
        if self.holds_the_view_at_new_output && self.heading.is_some() && before < first {
            self.first_row_of_the_view.get_or_insert(before);
        }
    }

    fn keep_the_rows_from(&mut self, oldest: u64) {
        self.number_of_the_oldest_row = oldest;
        if let Some(view) = self.first_row_of_the_view {
            self.move_the_view_to(view);
        }
        self.drop_the_rows_far_from_the_view();
    }

    fn keep_the_rows_that_leave_the_screen(&mut self, first: u64) {
        let before = self.number_of_the_first_row();
        if !self.is_in_the_history() || first <= before {
            return;
        }
        let leaving = usize::try_from(first - before).unwrap_or(usize::MAX);
        let numbered = (before..).zip(self.rows.iter_mut().take(leaving));
        for (number, row) in numbered {
            if let Some(row) = row.take() {
                self.history.insert(number, row);
            }
        }
    }

    fn forget_the_rows_but_the_last(&mut self) {
        self.rows.clear();
        self.history.clear();
        self.looked_at = 0..0;
        self.asked = None;
        self.rests_until_the_view_moves = false;
    }

    pub fn forget_the_rows(&mut self) {
        self.forget_the_rows_but_the_last();
        self.waiting.clear();
        self.sequence = None;
    }

    pub fn keep_what_is_sent_later(&mut self, is_sent_later: impl Fn(RequestNumber) -> bool) {
        self.asked = self.asked.filter(|(request, _)| is_sent_later(*request));
        self.waiting.clear();
    }

    fn rows_near_the_view(&self) -> Range<u64> {
        let Some(view) = self.first_row_of_the_view else {
            return 0..0;
        };
        let rows = self.count_of_rows();
        let beside = rows / 2;
        let start = view
            .saturating_sub(beside)
            .max(self.number_of_the_oldest_row);
        let end = (view + rows + beside).min(self.number_of_the_first_row());
        start..end.max(start)
    }

    fn drop_the_rows_far_from_the_view(&mut self) {
        let near = self.rows_near_the_view();
        let looked_at = self.looked_at.clone();
        self.history
            .retain(|number, _| near.contains(number) || looked_at.contains(number));
    }

    pub fn scroll_by(&mut self, rows: i64) -> bool {
        let first = self.number_of_the_first_row();
        let before = self.first_row_in_view();
        let wanted = before.saturating_add_signed(rows);
        self.move_the_view_to(wanted.min(first))
    }

    pub fn scroll_to(&mut self, edge: Edge) -> bool {
        match edge {
            Edge::Start => self.move_the_view_to(0),
            Edge::End => self.move_the_view_to(self.number_of_the_first_row()),
        }
    }

    pub fn show_near_the_middle(&mut self, row: u64) -> bool {
        self.move_the_view_to(row.saturating_sub(self.count_of_rows() / 2))
    }

    fn move_the_view_to(&mut self, row: u64) -> bool {
        if !self.is_the_main_screen() {
            return false;
        }
        let first = self.number_of_the_first_row();
        let row = row.max(self.number_of_the_oldest_row);
        let before = self.first_row_of_the_view;
        self.first_row_of_the_view = (row < first).then_some(row);
        let moved = self.first_row_of_the_view != before;
        if moved {
            self.rests_until_the_view_moves = false;
            self.drop_the_rows_far_from_the_view();
        }
        moved
    }

    #[must_use]
    pub fn wanted_rows(&self) -> Option<WantedRows> {
        let heading = self.heading?;
        self.sequence?;
        if self.asked.is_some() || self.rests_until_the_view_moves || !heading.is_the_main_screen()
        {
            return None;
        }
        let (first_row, count) = self
            .missing_rows_in(self.rows_near_the_view())
            .or_else(|| self.missing_rows_in(self.looked_at.clone()))?;
        Some(WantedRows {
            numbering: heading.numbering,
            first_row,
            count,
        })
    }

    fn missing_rows_in(&self, rows: Range<u64>) -> Option<(u64, u32)> {
        let start = rows.start.max(self.number_of_the_oldest_row);
        let end = rows.end.min(self.number_of_the_first_row());
        let mut missing = (start..end).filter(|number| !self.history.contains_key(number));
        let first = missing.next()?;
        let last = missing.next_back().unwrap_or(first);
        let count = (last - first + 1).min(MOST_ROWS_OF_A_READ);
        Some((first, u32::try_from(count).ok()?))
    }

    pub fn note_that_it_asked(&mut self, request: RequestNumber, wanted: WantedRows) {
        self.asked = Some((request, wanted));
    }

    fn waits_for(&self, request: RequestNumber) -> Option<WantedRows> {
        self.asked
            .filter(|(asked, _)| *asked == request)
            .map(|(_, wanted)| wanted)
    }

    pub fn take_the_history(&mut self, history: &History) -> bool {
        let Some(wanted) = self.waits_for(history.request) else {
            return false;
        };
        if self.numbering() == Some(history.numbering) {
            let first = self.number_of_the_first_row();
            let numbered = (history.number_of_the_first_row..).zip(&history.rows);
            for (number, row) in numbered.filter(|(number, _)| *number < first) {
                self.history.insert(number, KeptRow::of(row));
            }
            self.keep_the_rows_from(history.number_of_the_oldest_row);
        }
        if !history.more_follows {
            self.asked = None;
            self.rests_until_the_view_moves = self.wanted_rows() == Some(wanted);
        }
        true
    }

    #[must_use]
    pub fn holds_the_row_in_its_history(&self, row: u64) -> bool {
        row >= self.number_of_the_oldest_row
    }

    pub fn take_a_refusal(&mut self, request: RequestNumber) -> bool {
        let is_its_own = self.waits_for(request).is_some();
        if is_its_own {
            self.asked = None;
            self.rests_until_the_view_moves = true;
        }
        is_its_own
    }

    #[must_use]
    pub fn as_drawn(&self) -> DrawnScreen {
        let mut drawn = DrawnScreen::default();
        let Some(heading) = self.heading else {
            return drawn;
        };
        let first = self.first_row_in_view();
        let changed_rows = (0..heading.size.rows)
            .filter_map(|place| {
                let row = self.row(first + u64::from(place))?;
                Some((place, row.drawn.clone()))
            })
            .collect();
        drawn.take(ScreenPart {
            dimensions: Dimensions {
                columns: heading.size.columns,
                rows: heading.size.rows,
            },
            in_use: DrawnUse::Main {
                number_of_the_first_row: first,
            },
            numbering: heading.numbering.0,
            cursor: self.cursor_in_view(&heading),
            changed_rows,
            is_followed_by_more: false,
        });
        drawn
    }

    fn cursor_in_view(&self, heading: &Heading) -> DrawnCursor {
        let below = heading
            .number_of_the_first_row()
            .saturating_sub(self.first_row_in_view());
        let row = u64::from(heading.cursor.row) + below;
        let last = heading.size.rows.saturating_sub(1);
        let is_in_view = row <= u64::from(last);
        DrawnCursor {
            place: CellPlace {
                row: u16::try_from(row).unwrap_or(last).min(last),
                column: if is_in_view { heading.cursor.column } else { 0 },
            },
            is_hidden: !is_in_view || !heading.cursor.is_shown,
            shape: match heading.cursor.shape {
                ToldShape::OfTheViewer => None,
                ToldShape::Block => Some(CursorShape::Block),
                ToldShape::Underline => Some(CursorShape::Underline),
                ToldShape::Bar => Some(CursorShape::Bar),
            },
            blinks: heading.cursor.blinks,
        }
    }
}
