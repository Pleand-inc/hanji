mod state;

use std::collections::TryReserveError;
use std::slice::SliceIndex;

use crate::cell::{
    CELLS_OF_A_STEP, Cell, Kind, has_a_look, is_blank, is_empty, place_of_a_second_half,
    sum_of_the_further_points,
};
use crate::link_table::LinkNumber;
use crate::look_table::LookNumber;
use crate::place::Span;
use crate::points::{MOST_POINTS, Points};

const POINTS_RESERVED_AT_ONCE: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum End {
    Hard,
    Soft,
    SoftBehindAGap,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PutCharacters {
    pub bytes: usize,
    pub end: u16,
    pub last: Option<Cell>,
    pub covered_a_look: bool,
}

#[derive(Debug)]
pub struct Row {
    cells: Vec<Cell>,
    further_points: Vec<char>,
    links: Vec<Option<LinkNumber>>,
    end_of_the_written_cells: u16,
    end_of_the_further_points: u16,
    ends_softly: bool,
    last_cell_is_of_the_line: bool,
    #[cfg(test)]
    count_of_written_cells: usize,
}

impl Row {
    pub(crate) fn new(columns: u16) -> Result<Self, TryReserveError> {
        let count = usize::from(columns);
        let mut cells = Vec::new();
        cells.try_reserve_exact(count)?;
        cells.resize(count, Cell::empty(LookNumber::DEFAULT));
        Ok(Self {
            cells,
            further_points: Vec::new(),
            links: Vec::new(),
            end_of_the_written_cells: 0,
            end_of_the_further_points: 0,
            ends_softly: false,
            last_cell_is_of_the_line: false,
            #[cfg(test)]
            count_of_written_cells: 0,
        })
    }

    fn cells_to_write<Index: SliceIndex<[Cell]>>(
        &mut self,
        index: Index,
    ) -> Option<&mut Index::Output> {
        let cells = self.cells.get_mut(index);
        #[cfg(test)]
        {
            self.count_of_written_cells +=
                cells.as_deref().map_or(0, size_of_val) / size_of::<Cell>();
        }
        cells
    }

    #[cfg(test)]
    pub(crate) fn count_of_written_cells(&self) -> usize {
        self.count_of_written_cells
    }

    #[must_use]
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    #[must_use]
    pub fn ends_softly(&self) -> bool {
        self.ends_softly
    }

    #[must_use]
    pub fn points_at(&self, column: u16) -> Points {
        let mut points = Points::default();
        if let Some(first) = self.cell(column).and_then(Cell::character) {
            points.push(first);
            for point in self.further_points_at(column) {
                points.push(*point);
            }
        }
        points
    }

    fn further_points_at(&self, column: u16) -> &[char] {
        let from = self.further_points_before(column);
        let count = self
            .cell(column)
            .map_or(0, |cell| usize::from(cell.further_points()));
        self.further_points
            .get(from..from + count)
            .unwrap_or_default()
    }

    fn further_points_before(&self, column: u16) -> usize {
        if self.further_points.is_empty() {
            return 0;
        }
        let cells = self
            .cells
            .get(..usize::from(self.end_of_the_further_points))
            .unwrap_or(&self.cells);
        let (before, behind) = cells.split_at(usize::from(column).min(cells.len()));
        if before.len() <= behind.len() {
            sum_of_the_further_points(before)
        } else {
            self.further_points
                .len()
                .saturating_sub(sum_of_the_further_points(behind))
        }
    }

    fn note_the_further_points_of(&mut self, column: u16) {
        self.end_of_the_further_points = if self.further_points.is_empty() {
            column + 1
        } else {
            self.end_of_the_further_points.max(column + 1)
        };
    }

    fn note_the_cells_written_up_to(&mut self, end: u16) {
        self.end_of_the_written_cells = self.end_of_the_written_cells.max(end);
    }

    pub(crate) fn further_points(&self) -> &[char] {
        &self.further_points
    }

    pub(crate) fn has_links(&self) -> bool {
        !self.links.is_empty()
    }

    #[must_use]
    pub fn link_at(&self, column: u16) -> Option<LinkNumber> {
        self.links.get(usize::from(column)).copied().flatten()
    }

    pub(crate) fn give_a_link(
        &mut self,
        column: u16,
        link: Option<LinkNumber>,
    ) -> Result<(), TryReserveError> {
        if self.links.is_empty() && link.is_some() {
            self.links.try_reserve_exact(self.cells.len())?;
            self.links.resize(self.cells.len(), None);
        }
        let end = column + 1 + u16::from(self.is_a_second_half(column + 1));
        self.set_the_links_of(Span { first: column, end }, link);
        Ok(())
    }

    fn set_the_links_of(&mut self, span: Span, link: Option<LinkNumber>) {
        if let Some(links) = self.links.get_mut(span.indexes()) {
            links.fill(link);
        }
    }

    pub(crate) fn cell(&self, column: u16) -> Option<Cell> {
        self.cells.get(usize::from(column)).copied()
    }

    pub(crate) fn columns(&self) -> u16 {
        u16::try_from(self.cells.len()).unwrap_or(u16::MAX)
    }

    pub(crate) fn is_empty(&self) -> bool {
        is_empty(&self.cells)
    }

    fn cells_that_stay_when_cut_to(&self, columns: u16) -> &[Cell] {
        let edge = columns.min(self.columns());
        let end = edge.saturating_sub(u16::from(self.is_a_second_half(edge)));
        self.cells.get(..usize::from(end)).unwrap_or_default()
    }

    pub(crate) fn has_text_when_cut_to(&self, columns: u16) -> bool {
        !is_empty(self.cells_that_stay_when_cut_to(columns))
    }

    pub(crate) fn has_a_look_in(&self, span: Span) -> bool {
        has_a_look(self.cells.get(span.indexes()).unwrap_or_default())
    }

    pub(crate) fn count_of_cells_that_split_no_character(&self, span: Span) -> u16 {
        if !self.further_points.is_empty() {
            return 0;
        }
        let end = usize::from(span.end)
            .saturating_add(1)
            .min(self.cells.len());
        let with_the_next_one = self
            .cells
            .get(usize::from(span.first)..end)
            .unwrap_or_default();
        place_of_a_second_half(with_the_next_one)
            .and_then(|place| u16::try_from(place).ok())
            .map_or(span.count(), |place| place.saturating_sub(1))
    }

    pub(crate) fn put_letters(
        &mut self,
        column: u16,
        letters: impl ExactSizeIterator<Item = Cell>,
    ) {
        let count = u16::try_from(letters.len()).unwrap_or(u16::MAX);
        let span = Span {
            first: column,
            end: column.saturating_add(count),
        };
        if let Some(cells) = self.cells_to_write(span.indexes()) {
            for (cell, letter) in cells.iter_mut().zip(letters) {
                *cell = letter;
            }
        }
        self.note_the_cells_written_up_to(span.end);
        self.set_the_links_of(span, None);
        self.end_hard_after_a_change_of(span);
    }

    pub(crate) fn put_characters(
        &mut self,
        span: Span,
        characters: impl Iterator<Item = Cell>,
    ) -> PutCharacters {
        let mut put = PutCharacters {
            bytes: 0,
            end: span.first,
            last: None,
            covered_a_look: false,
        };
        let mut cells = self
            .cells_to_write(span.indexes())
            .unwrap_or_default()
            .iter_mut();
        for character in characters {
            let Some(first) = cells.next() else {
                break;
            };
            if character.is_the_first_of_two() {
                let Some(second) = cells.next() else {
                    break;
                };
                put.covered_a_look |= second.look() != LookNumber::DEFAULT;
                *second = Cell::second_of_two(character.look());
                put.end += 1;
            }
            put.covered_a_look |= first.look() != LookNumber::DEFAULT;
            *first = character;
            put.end += 1;
            put.bytes += character.character().map_or(0, char::len_utf8);
            put.last = Some(character);
        }
        let changed = Span {
            first: span.first,
            end: put.end,
        };
        self.note_the_cells_written_up_to(changed.end);
        self.set_the_links_of(changed, None);
        self.end_hard_after_a_change_of(changed);
        put
    }

    pub(crate) fn can_be_written_over(&self, span: Span) -> bool {
        self.further_points.is_empty() && self.whole_characters_of(span) == span
    }

    fn whole_characters_of(&self, span: Span) -> Span {
        Span {
            first: span
                .first
                .saturating_sub(u16::from(self.is_a_second_half(span.first))),
            end: span.end + u16::from(self.is_a_second_half(span.end)),
        }
    }

    pub(crate) fn is_a_second_half(&self, column: u16) -> bool {
        self.cell(column)
            .is_some_and(|cell| cell.kind() == Kind::SecondOfTwo)
    }

    pub(crate) fn set_the_end(&mut self, end: End) {
        self.ends_softly = end != End::Hard;
        self.last_cell_is_of_the_line = end == End::Soft;
    }

    pub(crate) fn begins_with_two_cells(&self) -> bool {
        self.cell(0)
            .is_some_and(|cell| cell.kind() == Kind::FirstOfTwo)
    }

    #[must_use]
    pub fn leaves_a_gap(&self) -> bool {
        self.ends_softly
            && !self.last_cell_is_of_the_line
            && self
                .cells
                .last()
                .is_some_and(|cell| cell.kind() == Kind::Empty)
    }

    pub(crate) fn cells_of_the_line(&self) -> u16 {
        if self.leaves_a_gap() {
            self.columns().saturating_sub(1)
        } else if self.ends_softly {
            self.columns()
        } else {
            self.count_of_cells_before_the_blank_ones()
        }
    }

    fn count_of_cells_before_the_blank_ones(&self) -> u16 {
        u16::try_from(self.cells_before_the_blank_ones().len()).unwrap_or(u16::MAX)
    }

    pub(crate) fn cells_before_the_blank_ones(&self) -> &[Cell] {
        let mut left = self
            .cells
            .get(..usize::from(self.end_of_the_written_cells))
            .unwrap_or(&self.cells);
        while let Some((before, step)) = left
            .len()
            .checked_sub(CELLS_OF_A_STEP)
            .and_then(|end| left.split_at_checked(end))
            && is_blank(step)
        {
            left = before;
        }
        let blank = Cell::empty(LookNumber::DEFAULT);
        while let Some((last, before)) = left.split_last()
            && *last == blank
        {
            left = before;
        }
        left
    }

    pub(crate) fn cells_up_to_the_last(&self, is_of_the_line: impl Fn(Cell) -> bool) -> u16 {
        self.cells
            .iter()
            .rposition(|cell| is_of_the_line(*cell))
            .and_then(|column| u16::try_from(column + 1).ok())
            .unwrap_or(0)
    }

    pub(crate) fn characters(&self) -> impl Iterator<Item = (Cell, &[char])> {
        let mut from = 0;
        self.cells.iter().map(move |cell| {
            let end = from + usize::from(cell.further_points());
            let further = self.further_points.get(from..end).unwrap_or_default();
            from = end;
            (*cell, further)
        })
    }

    pub(crate) fn first_cell_of(&self, column: u16) -> u16 {
        column.saturating_sub(u16::from(self.is_a_second_half(column)))
    }

    pub(crate) fn append_further_points(&mut self, points: &[char]) -> Result<(), TryReserveError> {
        self.reserve_further_points(points.len())?;
        self.further_points.extend_from_slice(points);
        Ok(())
    }

    pub(crate) fn clear(&mut self, empty: Cell) {
        if empty == Cell::empty(LookNumber::DEFAULT) {
            let written = usize::from(self.end_of_the_written_cells).min(self.cells.len());
            if let Some(cells) = self.cells_to_write(..written) {
                cells.fill(empty);
            }
            self.end_of_the_written_cells = 0;
        } else {
            if let Some(cells) = self.cells_to_write(..) {
                cells.fill(empty);
            }
            self.end_of_the_written_cells = self.columns();
        }
        self.further_points = Vec::new();
        self.links = Vec::new();
        self.ends_softly = false;
    }

    pub(crate) fn erase(&mut self, span: Span, empty: Cell) -> Span {
        let whole = self.whole_characters_of(span);
        self.forget_the_further_points_of(whole);
        if let Some(cells) = self.cells_to_write(whole.indexes()) {
            cells.fill(empty);
        }
        if empty != Cell::empty(LookNumber::DEFAULT) {
            self.note_the_cells_written_up_to(whole.end);
        }
        self.set_the_links_of(whole, None);
        self.end_hard_after_a_change_of(whole);
        whole
    }

    fn forget_the_further_points_of(&mut self, span: Span) {
        let from = self.further_points_before(span.first);
        let to = self.further_points_before(span.end);
        if from < to && to <= self.further_points.len() {
            drop(self.further_points.drain(from..to));
        }
    }

    fn end_hard_after_a_change_of(&mut self, span: Span) {
        if span.end >= self.columns() {
            self.ends_softly = false;
        }
    }

    pub(crate) fn insert(&mut self, span: Span, empty: Cell) -> Span {
        let first = self.empty_a_character_split_at(span.first, empty);
        let end = self.columns();
        let pushed_out = Span {
            first: end.saturating_sub(span.count()),
            end,
        };
        self.erase(pushed_out, empty);
        if let Some(cells) = self.cells_to_write(usize::from(span.first)..) {
            cells.rotate_right(usize::from(span.count()).min(cells.len()));
        }
        self.end_of_the_written_cells = end;
        self.end_of_the_further_points = end;
        if let Some(links) = self.links.get_mut(usize::from(span.first)..) {
            links.rotate_right(usize::from(span.count()).min(links.len()));
        }
        Span { first, end }
    }

    fn empty_a_character_split_at(&mut self, column: u16, empty: Cell) -> u16 {
        if self.is_a_second_half(column) {
            let second_half = Span {
                first: column,
                end: column + 1,
            };
            self.erase(second_half, empty).first
        } else {
            column
        }
    }

    pub(crate) fn delete(&mut self, span: Span, empty: Cell) -> Span {
        let first = self.erase(span, empty).first;
        if let Some(cells) = self.cells_to_write(usize::from(span.first)..) {
            cells.rotate_left(usize::from(span.count()).min(cells.len()));
        }
        if let Some(links) = self.links.get_mut(usize::from(span.first)..) {
            links.rotate_left(usize::from(span.count()).min(links.len()));
        }
        let changed = Span {
            first,
            end: self.columns(),
        };
        if empty != Cell::empty(LookNumber::DEFAULT) {
            self.note_the_cells_written_up_to(changed.end);
        }
        self.end_hard_after_a_change_of(changed);
        changed
    }

    pub(crate) fn put(&mut self, column: u16, cell: Cell) {
        let place = usize::from(column);
        if let Some(first) = self.cells_to_write(place) {
            *first = cell;
        }
        if cell.further_points() > 0 {
            self.note_the_further_points_of(column);
        }
        let mut end = column + 1;
        if cell.kind() == Kind::FirstOfTwo {
            if let Some(second) = self.cells_to_write(place + 1) {
                *second = Cell::second_of_two(cell.look());
            }
            end += 1;
        }
        self.note_the_cells_written_up_to(end);
        self.set_the_links_of(Span { first: column, end }, None);
        self.end_hard_after_a_change_of(Span { first: column, end });
    }

    pub(crate) fn widen(&mut self, column: u16) {
        if let Some(cell) = self.cell(column)
            && let Some(character) = cell.character()
        {
            let mut widened = Cell::first_of_two(character, cell.look());
            widened.take_further_points(cell.further_points());
            let link = self.link_at(column);
            self.put(column, widened);
            self.set_the_links_of(
                Span {
                    first: column,
                    end: column + 2,
                },
                link,
            );
        }
    }

    pub(crate) fn narrow(&mut self, column: u16) {
        if let Some(cell) = self.cell(column)
            && let Some(character) = cell.character()
        {
            let mut narrowed = Cell::of_one(character, cell.look());
            narrowed.take_further_points(cell.further_points());
            let link = self.link_at(column);
            self.put(column, narrowed);
            self.put(column + 1, Cell::empty(cell.look()));
            self.set_the_links_of(
                Span {
                    first: column,
                    end: column + 1,
                },
                link,
            );
        }
    }

    pub(crate) fn add_further_points(
        &mut self,
        column: u16,
        points: &[char],
    ) -> Result<(), TryReserveError> {
        let held = self.further_points_at(column).len();
        let room = (MOST_POINTS - 1).saturating_sub(held);
        let added = points.get(..points.len().min(room)).unwrap_or_default();
        let from = self.further_points_before(column) + held;
        self.reserve_further_points(added.len())?;
        self.note_the_further_points_of(column);
        self.further_points.extend_from_slice(added);
        if let Some(moved) = self.further_points.get_mut(from..) {
            moved.rotate_right(added.len().min(moved.len()));
        }
        if let Some(cell) = self.cells_to_write(usize::from(column)) {
            cell.take_further_points(u8::try_from(added.len()).unwrap_or(u8::MAX));
        }
        Ok(())
    }

    fn reserve_further_points(&mut self, count: usize) -> Result<(), TryReserveError> {
        let held = self.further_points.len();
        if self.further_points.capacity() - held >= count {
            return Ok(());
        }
        let most = self.cells.len() * (MOST_POINTS - 1);
        let more = POINTS_RESERVED_AT_ONCE
            .min(most.saturating_sub(held))
            .max(count);
        self.further_points.try_reserve_exact(more)
    }

    pub(crate) fn copy(&self) -> Result<Self, TryReserveError> {
        self.cut_to(self.columns())
    }

    pub(crate) fn cut_to(&self, columns: u16) -> Result<Self, TryReserveError> {
        let cells_that_stay = self.cells_that_stay_when_cut_to(columns);
        let end = u16::try_from(cells_that_stay.len()).unwrap_or(u16::MAX);
        let mut cells = Vec::new();
        cells.try_reserve_exact(usize::from(columns))?;
        cells.extend_from_slice(cells_that_stay);
        cells.resize(usize::from(columns), Cell::empty(LookNumber::DEFAULT));
        let mut row = Self {
            cells,
            further_points: Vec::new(),
            links: Vec::new(),
            end_of_the_written_cells: end.min(self.end_of_the_written_cells),
            end_of_the_further_points: end.min(self.end_of_the_further_points),
            ends_softly: false,
            last_cell_is_of_the_line: false,
            #[cfg(test)]
            count_of_written_cells: 0,
        };
        if !self.further_points.is_empty() {
            let further_points = self
                .further_points
                .get(..self.further_points_before(end))
                .unwrap_or_default();
            row.further_points.try_reserve_exact(further_points.len())?;
            row.further_points.extend_from_slice(further_points);
        }
        if !self.links.is_empty() {
            row.links.try_reserve_exact(row.cells.len())?;
            row.links
                .extend(self.links.iter().copied().take(usize::from(end)));
            row.links.resize(row.cells.len(), None);
        }
        if self.ends_softly && columns == self.columns() {
            row.ends_softly = true;
            row.last_cell_is_of_the_line = self.last_cell_is_of_the_line;
        }
        Ok(row)
    }
}

#[cfg(test)]
mod tests {
    use super::Row;
    use crate::cell::Cell;
    use crate::look_table::LookNumber;
    use crate::place::Span;

    fn empty() -> Cell {
        Cell::empty(LookNumber::DEFAULT)
    }

    fn row_of_6_with_a_further_point_on_each_letter() -> Row {
        let mut row = Row::new(6).unwrap();
        for (column, letter) in (0..).zip("abcd".chars()) {
            row.put(column, Cell::of_one(letter, LookNumber::DEFAULT));
        }
        for (column, point) in [(2, 'C'), (0, 'A'), (3, 'D'), (1, 'B')] {
            row.add_further_points(column, &[point]).unwrap();
        }
        row
    }

    fn points_of(row: &Row) -> Vec<String> {
        (0..row.columns())
            .map(|column| row.points_at(column).as_slice().iter().collect())
            .collect()
    }

    #[test]
    fn further_points_belong_to_their_character_in_whatever_order_they_came() {
        let row = row_of_6_with_a_further_point_on_each_letter();
        assert_eq!(points_of(&row), ["aA", "bB", "cC", "dD", "", ""]);
    }

    #[test]
    fn further_points_come_after_those_that_the_character_has() {
        let mut row = row_of_6_with_a_further_point_on_each_letter();
        row.add_further_points(1, &['1', '2']).unwrap();
        assert_eq!(points_of(&row), ["aA", "bB12", "cC", "dD", "", ""]);
    }

    #[test]
    fn a_character_keeps_16_points_and_drops_the_rest() {
        let mut row = row_of_6_with_a_further_point_on_each_letter();
        row.add_further_points(1, &['1'; 10]).unwrap();
        row.add_further_points(1, &['2'; 10]).unwrap();
        row.add_further_points(1, &['3'; 10]).unwrap();
        assert_eq!(
            points_of(&row)[1],
            format!("bB{}{}", "1".repeat(10), "2".repeat(4))
        );
        assert_eq!(points_of(&row)[2], "cC");
    }

    #[test]
    fn further_points_go_with_an_erased_character_and_stay_with_the_others() {
        let mut row = row_of_6_with_a_further_point_on_each_letter();
        row.erase(Span { first: 1, end: 3 }, empty());
        assert_eq!(points_of(&row), ["aA", "", "", "dD", "", ""]);
    }

    #[test]
    fn further_points_move_with_their_characters() {
        let mut inserted = row_of_6_with_a_further_point_on_each_letter();
        inserted.insert(Span { first: 1, end: 4 }, empty());
        assert_eq!(points_of(&inserted), ["aA", "", "", "", "bB", "cC"]);
        let mut deleted = row_of_6_with_a_further_point_on_each_letter();
        deleted.delete(Span { first: 1, end: 3 }, empty());
        assert_eq!(points_of(&deleted), ["aA", "dD", "", "", "", ""]);
    }

    #[test]
    fn a_further_point_is_added_to_a_character_that_moved_to_the_last_column() {
        let mut row = row_of_6_with_a_further_point_on_each_letter();
        row.insert(Span { first: 0, end: 2 }, empty());
        row.add_further_points(5, &['1']).unwrap();
        row.add_further_points(2, &['2']).unwrap();
        assert_eq!(points_of(&row), ["", "", "aA2", "bB", "cC", "dD1"]);
    }

    #[test]
    fn further_points_begin_again_left_of_those_that_a_row_had() {
        let mut row = row_of_6_with_a_further_point_on_each_letter();
        row.erase(Span { first: 0, end: 6 }, empty());
        for (column, letter) in [(0, 'x'), (1, 'y')] {
            row.put(column, Cell::of_one(letter, LookNumber::DEFAULT));
            row.add_further_points(column, &['1']).unwrap();
        }
        row.add_further_points(0, &['2']).unwrap();
        assert_eq!(points_of(&row), ["x12", "y1", "", "", "", ""]);
    }

    #[test]
    fn a_row_that_is_cut_keeps_the_further_points_of_the_characters_that_fit() {
        let row = row_of_6_with_a_further_point_on_each_letter();
        assert_eq!(points_of(&row.cut_to(3).unwrap()), ["aA", "bB", "cC"]);
    }

    #[test]
    fn no_written_cell_is_missed_after_any_two_changes() {
        let red = Cell::empty(LookNumber::of(7));
        let letter = Cell::of_a_letter(b'x', LookNumber::DEFAULT);
        let wide = Cell::first_of_two('界', LookNumber::DEFAULT);
        let changes: [fn(&mut Row, u16, Cell); 9] = [
            |row, column, _| row.put(column, Cell::of_a_letter(b'x', LookNumber::DEFAULT)),
            |row, column, _| {
                row.put(column.min(4), Cell::first_of_two('界', LookNumber::DEFAULT));
            },
            |row, column, empty| {
                row.erase(
                    Span {
                        first: column,
                        end: 6,
                    },
                    empty,
                );
            },
            |row, column, empty| {
                row.erase(
                    Span {
                        first: 0,
                        end: column,
                    },
                    empty,
                );
            },
            |row, column, empty| {
                row.insert(
                    Span {
                        first: column,
                        end: 6,
                    },
                    empty,
                );
            },
            |row, column, empty| {
                row.insert(
                    Span {
                        first: column,
                        end: column + 1,
                    },
                    empty,
                );
            },
            |row, column, empty| {
                row.delete(
                    Span {
                        first: column,
                        end: column + 1,
                    },
                    empty,
                );
            },
            |row, _, empty| row.clear(empty),
            |row, column, _| *row = row.cut_to(column + 1).unwrap().cut_to(6).unwrap(),
        ];
        let steps: Vec<_> = changes
            .iter()
            .flat_map(|change| (0..6).map(move |column| (change, column)))
            .flat_map(|(change, column)| [empty(), red].map(|empty| (change, column, empty)))
            .collect();
        for (first, first_column, first_empty) in &steps {
            for (second, second_column, second_empty) in &steps {
                let mut row = Row::new(6).unwrap();
                row.put_letters(0, [letter; 2].into_iter());
                row.put_characters(Span { first: 2, end: 4 }, [wide].into_iter());
                first(&mut row, *first_column, *first_empty);
                second(&mut row, *second_column, *second_empty);
                let written = row.cells().iter().rposition(|cell| *cell != empty());
                assert_eq!(
                    row.cells_before_the_blank_ones().len(),
                    written.map_or(0, |last| last + 1)
                );
                row.clear(empty());
                assert_eq!(row.cells(), [empty(); 6]);
            }
        }
    }

    #[test]
    fn a_cleared_row_has_no_points() {
        let mut row = row_of_6_with_a_further_point_on_each_letter();
        row.clear(empty());
        row.put(0, Cell::of_one('x', LookNumber::DEFAULT));
        assert_eq!(points_of(&row), ["x", "", "", "", "", ""]);
    }
}
