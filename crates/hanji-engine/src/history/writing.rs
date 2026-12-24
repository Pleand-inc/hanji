use std::collections::TryReserveError;

use super::numbers::character_of;
use super::pieces::{
    EMPTY, EMPTY_WITH_A_BACKGROUND, EMPTY_WITH_A_LOOK_ALONE, GAP, LINK, LOOK, NO_LINK, SHAPE,
    cells_in_the_text, cells_of_the_kind, parts_of_a_link, shape_of,
};
use super::{CELLS_AT_WHICH_A_LINE_IS_FULL, EndOfTheText, History, Line};
use crate::cell::{Cell, Kind, count_of_letters_in};
use crate::link_table::LinkNumber;
use crate::look::Color;
use crate::look_table::{LookNumber, LookTable};
use crate::points::MOST_POINTS;
use crate::row::Row;

const MOST_BYTES_OF_A_CHARACTER: usize = 4;
const MOST_BYTES_OF_A_SHAPE: usize = 2;
const MOST_BYTES_OF_A_LOOK: usize = 5;
const MOST_BYTES_OF_A_LINK: usize = 21;

pub fn most_bytes_of(row: &Row) -> usize {
    let mut look = LookNumber::DEFAULT;
    let mut link = None;
    let mut bytes = MOST_BYTES_OF_A_LOOK + MOST_BYTES_OF_A_CHARACTER;
    for (column, (cell, further_points)) in (0..).zip(row.characters()) {
        let link_of_the_cell = row.link_at(column);
        bytes += MOST_BYTES_OF_A_SHAPE
            + (1 + further_points.len()) * MOST_BYTES_OF_A_CHARACTER
            + usize::from(cell.look() != look) * MOST_BYTES_OF_A_LOOK
            + usize::from(link_of_the_cell != link) * MOST_BYTES_OF_A_LINK;
        look = cell.look();
        link = link_of_the_cell;
    }
    bytes
}

pub fn most_bytes_of_a_line_with(cells: u16) -> usize {
    let bytes_of_a_gap = MOST_BYTES_OF_A_LOOK + MOST_BYTES_OF_A_CHARACTER;
    let bytes_of_a_cell = MOST_BYTES_OF_A_LOOK
        + MOST_BYTES_OF_A_LINK
        + MOST_BYTES_OF_A_SHAPE
        + MOST_POINTS * MOST_BYTES_OF_A_CHARACTER;
    usize::from(cells) * (bytes_of_a_cell + bytes_of_a_gap) + bytes_of_a_gap
}

fn needs_a_shape(cell: Cell, character: char) -> bool {
    cell.further_points() > 0 || cells_in_the_text(character) != cells_of_the_kind(cell.kind())
}

impl History {
    pub fn end_the_last_row(&mut self, looks: &LookTable) {
        let look = self.end_of_the_text.look_of_the_gap;
        let keeps_the_look_of_its_last_cell =
            self.last_row_goes_on && self.leaves_a_gap() && look != LookNumber::DEFAULT;
        if keeps_the_look_of_its_last_cell
            && self.push_an_empty_cell(look, looks).is_ok()
            && let Some(line) = self.lines.back_mut()
        {
            line.cells += 1;
        }
        self.last_row_goes_on = false;
    }

    pub(super) fn add(&mut self, row: &Row, looks: &LookTable) -> Result<(), TryReserveError> {
        let begins_a_line = !self.last_row_goes_on;
        if begins_a_line {
            self.begin_a_line()?;
        }
        let place = self.blocks.end();
        let end_of_the_text = self.end_of_the_text;
        let added = self.add_to_the_last_line(row, looks);
        if added.is_ok() {
            self.end_of_the_rows = self.end_of_the_rows.wrapping_add(1);
            self.last_row_goes_on = row.ends_softly() && !self.is_the_last_line_full();
        } else {
            self.blocks.cut_at(place);
            self.end_of_the_text = end_of_the_text;
            self.last_row_goes_on = false;
            if begins_a_line {
                self.lines.pop_back();
            }
        }
        added
    }

    fn begin_a_line(&mut self) -> Result<(), TryReserveError> {
        self.make_room_for_a_line()?;
        self.lines.push_back(Line {
            place: self.blocks.end(),
            first_row: self.end_of_the_rows,
            cells: 0,
            has_characters_of_two_cells: false,
            was_trimmed: false,
        });
        self.end_of_the_text = EndOfTheText::default();
        Ok(())
    }

    fn is_the_last_line_full(&self) -> bool {
        self.lines
            .back()
            .is_some_and(|line| line.cells >= CELLS_AT_WHICH_A_LINE_IS_FULL)
    }

    fn add_to_the_last_line(
        &mut self,
        row: &Row,
        looks: &LookTable,
    ) -> Result<(), TryReserveError> {
        let cells_of_the_row = row.cells_of_the_line();
        let mut cells = cells_of_the_row;
        if self.has_a_gap_that_nothing_needs(row) {
            self.push_an_empty_cell(self.end_of_the_text.look_of_the_gap, looks)?;
            cells += 1;
        } else {
            self.write_that_the_gap_has_no_look_before(row)?;
        }
        if cells_of_the_row == 0 && self.last_row_goes_on {
            self.push(EMPTY)?;
            cells += 1;
        }
        let mut has_characters_of_two_cells = false;
        let mut left = row
            .cells()
            .get(..usize::from(cells_of_the_row))
            .unwrap_or(row.cells());
        let mut further_points_left = row.further_points();
        loop {
            if !row.has_links() {
                let count = self.push_the_letters_at_the_start_of(left)?;
                left = left.get(count..).unwrap_or_default();
                let count = self.push_the_equal_characters_at_the_start_of(left)?;
                left = left.get(count..).unwrap_or_default();
            }
            let Some((cell, cells_behind)) = left.split_first() else {
                break;
            };
            let (further_points, further_points_behind) = further_points_left
                .split_at_checked(usize::from(cell.further_points()))
                .unwrap_or_default();
            match cell.kind() {
                Kind::SecondOfTwo => has_characters_of_two_cells = true,
                Kind::Empty => self.push_an_empty_cell(cell.look(), looks)?,
                Kind::OneCell | Kind::FirstOfTwo => {
                    let count_of_those_left = u16::try_from(left.len()).unwrap_or(u16::MAX);
                    let column = cells_of_the_row.saturating_sub(count_of_those_left);
                    self.change_the_link(row.link_at(column))?;
                    self.push_a_character(*cell, further_points)?;
                }
            }
            left = cells_behind;
            further_points_left = further_points_behind;
        }
        let look_of_the_gap = row
            .cells()
            .last()
            .filter(|_| row.leaves_a_gap())
            .map_or(LookNumber::DEFAULT, |gap| gap.look());
        self.end_of_the_text.look_of_the_gap = look_of_the_gap;
        self.end_of_the_text.cells_of_the_last_row = cells_of_the_row;
        self.write_the_look_of_the_gap()?;
        if let Some(line) = self.lines.back_mut() {
            line.cells += cells;
            line.has_characters_of_two_cells |= has_characters_of_two_cells;
        }
        Ok(())
    }

    pub(super) fn write_the_look_of_the_gap(&mut self) -> Result<(), TryReserveError> {
        let look = self.end_of_the_text.look_of_the_gap;
        if look == LookNumber::DEFAULT {
            return Ok(());
        }
        self.change_the_look(look)?;
        self.push(GAP)
    }

    fn write_that_the_gap_has_no_look_before(&mut self, next: &Row) -> Result<(), TryReserveError> {
        let takes_the_look_of_the_next = self.leaves_a_gap()
            && self.end_of_the_text.look_of_the_gap == LookNumber::DEFAULT
            && next
                .cell(0)
                .is_some_and(|cell| cell.look() != LookNumber::DEFAULT);
        if takes_the_look_of_the_next {
            self.change_the_look(LookNumber::DEFAULT)?;
            self.push(GAP)?;
        }
        Ok(())
    }

    fn push_the_letters_at_the_start_of(
        &mut self,
        cells: &[Cell],
    ) -> Result<usize, TryReserveError> {
        if self.end_of_the_text.link.is_some() {
            return Ok(0);
        }
        let count = count_of_letters_in(cells, self.end_of_the_text.look);
        let mut letters = cells.get(..count).unwrap_or_default();
        while !letters.is_empty() {
            let pushed = self.blocks.push_the_letters_that_fit(letters);
            if pushed == 0 {
                self.make_room_for_the_last_line()?;
            }
            letters = letters.get(pushed..).unwrap_or_default();
        }
        Ok(count)
    }

    fn push_the_equal_characters_at_the_start_of(
        &mut self,
        cells: &[Cell],
    ) -> Result<usize, TryReserveError> {
        let [cell, next, ..] = cells else {
            return Ok(0);
        };
        if cell != next {
            return Ok(0);
        }
        let character = if *cell == Cell::empty(LookNumber::DEFAULT) {
            EMPTY
        } else if let Some(character) = cell.character()
            && self.end_of_the_text.link.is_none()
            && !needs_a_shape(*cell, character)
        {
            self.change_the_look(cell.look())?;
            character
        } else {
            return Ok(0);
        };
        let count = cells.iter().take_while(|other| *other == cell).count();
        self.push_repeatedly(character, count)?;
        Ok(count)
    }

    fn push_repeatedly(&mut self, character: char, count: usize) -> Result<(), TryReserveError> {
        let mut buffer = [0; MOST_BYTES_OF_A_CHARACTER];
        let bytes = character.encode_utf8(&mut buffer).as_bytes();
        let fitting = self.blocks.push_as_often_as_it_fits(bytes, count);
        for _ in fitting..count {
            self.push(character)?;
        }
        Ok(())
    }

    pub(super) fn has_a_gap_that_nothing_needs(&self, next: &Row) -> bool {
        self.leaves_a_gap() && !next.begins_with_two_cells()
    }

    pub(super) fn leaves_a_gap(&self) -> bool {
        let cells = self.end_of_the_text.cells_of_the_last_row;
        0 < cells && cells < self.columns
    }

    fn push_an_empty_cell(
        &mut self,
        look: LookNumber,
        looks: &LookTable,
    ) -> Result<(), TryReserveError> {
        if look == LookNumber::DEFAULT {
            return self.push(EMPTY);
        }
        self.change_the_look(look)?;
        self.push(if looks.look(look).background == Color::Default {
            EMPTY_WITH_A_LOOK_ALONE
        } else {
            EMPTY_WITH_A_BACKGROUND
        })
    }

    fn push_a_character(
        &mut self,
        cell: Cell,
        further_points: &[char],
    ) -> Result<(), TryReserveError> {
        let Some(first) = cell.character() else {
            return Ok(());
        };
        self.change_the_look(cell.look())?;
        if needs_a_shape(cell, first) {
            self.push(SHAPE)?;
            self.push(shape_of(cell))?;
        }
        self.push(first)?;
        for point in further_points {
            self.push(*point)?;
        }
        Ok(())
    }

    fn change_the_look(&mut self, look: LookNumber) -> Result<(), TryReserveError> {
        if look != self.end_of_the_text.look {
            self.push(LOOK)?;
            self.push(character_of(look.number()))?;
            self.end_of_the_text.look = look;
        }
        Ok(())
    }

    fn change_the_link(&mut self, link: Option<LinkNumber>) -> Result<(), TryReserveError> {
        if link == self.end_of_the_text.link {
            return Ok(());
        }
        match link {
            Some(link) => {
                self.push(LINK)?;
                for part in parts_of_a_link(link) {
                    self.push(part)?;
                }
            }
            None => self.push(NO_LINK)?,
        }
        self.end_of_the_text.link = link;
        Ok(())
    }

    fn push(&mut self, character: char) -> Result<(), TryReserveError> {
        let mut buffer = [0; MOST_BYTES_OF_A_CHARACTER];
        let bytes = character.encode_utf8(&mut buffer).as_bytes();
        if self.blocks.push_as_often_as_it_fits(bytes, 1) == 1 {
            return Ok(());
        }
        for byte in bytes {
            while !self.blocks.push(*byte) {
                self.make_room_for_the_last_line()?;
            }
        }
        Ok(())
    }
}
