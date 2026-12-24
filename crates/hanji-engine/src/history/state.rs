use std::str;

use super::blocks::{BYTES_OF_A_BLOCK, Blocks, distance};
use super::pieces::{Piece, Pieces, cells_of_the_kind};
use super::wrapping::Wrapping;
use super::writing::most_bytes_of_a_line_with;
use super::{
    CELLS_AT_WHICH_A_LINE_IS_FULL, EndOfTheText, History, LINES_RESERVED_AT_ONCE, Line, MOST_BYTES,
    MOST_LINES,
};
use crate::cell::{Cell, Kind};
use crate::link_table::LinkTable;
use crate::look_table::LookTable;
use crate::reads::Numbering;
use crate::refusal::Refusal;
use crate::state::{PartOfTheState, StateWriter, count_of_at_most, demand};

const MOST_PLACES_OF_LINES: usize = MOST_LINES + LINES_RESERVED_AT_ONCE;
const MOST_CELLS_THAT_A_ROW_ADDS: u16 = 1_001;
const MOST_CELLS_OF_A_LINE: u16 = CELLS_AT_WHICH_A_LINE_IS_FULL - 1 + MOST_CELLS_THAT_A_ROW_ADDS;

#[derive(Debug, Default)]
struct ReadText {
    cells: u16,
    cells_of_the_line: u16,
    has_characters_of_two_cells: bool,
    end: EndOfTheText,
}

impl PartOfTheState for Blocks {
    fn write_to(&self, state: &mut StateWriter) {
        self.has_places().write_to(state);
        state.put_a_count(self.count());
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let has_places = bool::read_from(state)?;
        let count = count_of_at_most(state, MOST_BYTES / BYTES_OF_A_BLOCK)?;
        demand(has_places || count == 0)?;
        let mut blocks = Self::default();
        if has_places {
            blocks.reserve_places()?;
        }
        for _ in 0..count {
            blocks.add_a_block()?;
        }
        Ok(blocks)
    }
}

impl History {
    pub fn write_to(&self, state: &mut StateWriter) {
        self.numbering.write_to(state);
        self.number_after_the_last_row.write_to(state);
        self.last_row_goes_on.write_to(state);
        self.blocks.write_to(state);
        state.put_a_count(self.blocks.bytes_before(self.place_of_the_oldest_line()));
        state.put_a_count(self.lines.capacity());
        state.put_a_count(self.lines.len());
        for (index, line) in self.lines.iter().enumerate() {
            let end = self.end_of_the_line(index);
            line.cells.write_to(state);
            line.was_trimmed.write_to(state);
            state.put_a_count(distance(line.place, end));
            for byte in self.blocks.bytes_between(line.place, end) {
                byte.write_to(state);
            }
        }
    }

    pub fn read_from(state: &mut &[u8], columns: u16) -> Result<Self, Refusal> {
        let mut history = Self {
            numbering: Numbering::read_from(state)?,
            number_after_the_last_row: u64::read_from(state)?,
            last_row_goes_on: bool::read_from(state)?,
            blocks: Blocks::read_from(state)?,
            gave_rows_back: true,
            ..Self::new(columns)
        };
        let bytes_before = count_of_at_most(state, BYTES_OF_A_BLOCK - 1)?;
        for _ in 0..bytes_before {
            demand(history.blocks.push(0))?;
        }
        let places = count_of_at_most(state, MOST_PLACES_OF_LINES)?;
        history.lines.try_reserve_exact(places)?;
        demand(history.bytes() <= MOST_BYTES)?;
        for _ in 0..count_of_at_most(state, places.min(MOST_LINES))? {
            history.read_a_line(state)?;
        }
        demand(history.count_of_rows_as_a_number() <= history.number_after_the_last_row)?;
        demand(!history.last_row_goes_on || history.may_go_on())?;
        Ok(history)
    }

    fn read_a_line(&mut self, state: &mut &[u8]) -> Result<(), Refusal> {
        let cells = u16::read_from(state)?;
        let was_trimmed = bool::read_from(state)?;
        let length = count_of_at_most(state, self.blocks.room())?;
        let (text, rest) = state.split_at_checked(length).ok_or(Refusal::NotTaken)?;
        *state = rest;
        let read = read_the_text(text, self.columns)?;
        demand(cells == read.cells || was_trimmed && cells < read.cells)?;
        demand(cells >= read.cells_of_the_line)?;
        demand(length <= most_bytes_of_a_line_with(read.cells))?;
        self.lines.push_back(Line {
            place: self.blocks.end(),
            first_row: self.end_of_the_rows,
            cells,
            has_characters_of_two_cells: read.has_characters_of_two_cells,
            was_trimmed,
        });
        for byte in text {
            demand(self.blocks.push(*byte))?;
        }
        let rows = self.rows_of_the_line_at(self.lines.len().saturating_sub(1), self.columns);
        self.end_of_the_rows = self
            .end_of_the_rows
            .wrapping_add(u32::try_from(rows).unwrap_or(u32::MAX));
        self.end_of_the_text = read.end;
        Ok(())
    }

    fn may_go_on(&self) -> bool {
        self.lines.back().is_some_and(|line| {
            !line.was_trimmed
                && line.cells < CELLS_AT_WHICH_A_LINE_IS_FULL
                && self.end_of_the_text.cells_of_the_last_row + 1 >= self.columns
        })
    }

    pub fn names_only(&self, looks: &LookTable, links: &LinkTable) -> bool {
        (0..self.lines.len()).all(|line| {
            let mut pieces = self.pieces_of(line, u16::MAX);
            while let Some(piece) = pieces.next_piece() {
                let is_known = match piece {
                    Piece::Gap(look) => looks.holds(look),
                    Piece::Cell(cell, link) => {
                        looks.holds(cell.look()) && link.is_none_or(|link| links.has_begun(link))
                    }
                };
                if !is_known {
                    return false;
                }
            }
            true
        })
    }
}

fn read_the_text(text: &[u8], columns: u16) -> Result<ReadText, Refusal> {
    demand(str::from_utf8(text).is_ok())?;
    let mut pieces = Pieces::new(text.iter().copied(), MOST_CELLS_OF_A_LINE);
    let mut wrapping = Wrapping::new(columns);
    let mut read = ReadText::default();
    let mut bytes = 0;
    while let Some(piece) = pieces.next_piece() {
        if let Piece::Cell(cell, _) = piece {
            let cells = cells_of_the_kind(cell.kind());
            wrapping.place(cells);
            read.cells += cells;
            if pieces.ends_with_a_cell_of_the_line() {
                read.cells_of_the_line = read.cells;
            }
            read.has_characters_of_two_cells |= cell.kind() == Kind::FirstOfTwo;
            demand(is_whole(cell, pieces.further_points().as_slice()))?;
        }
        bytes = pieces.bytes_after_the_last_piece();
        read.end = EndOfTheText {
            look: pieces.look(),
            link: pieces.link(),
            cells_of_the_last_row: wrapping.cells_in_the_row(),
            look_of_the_gap: piece.look_of_a_gap(),
        };
    }
    demand(distance(0, bytes) == text.len())?;
    Ok(read)
}

fn is_whole(cell: Cell, further_points: &[char]) -> bool {
    further_points.len() == usize::from(cell.further_points())
        && cell
            .character()
            .iter()
            .chain(further_points)
            .all(|point| !point.is_control())
}
