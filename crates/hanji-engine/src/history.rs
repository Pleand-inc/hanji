mod blocks;
mod numbers;
mod pieces;
mod reading;
mod state;
mod wrapping;
mod writing;

use std::collections::{TryReserveError, VecDeque};
use std::mem;

use crate::cell::has_a_look;
use crate::link_table::LinkNumber;
use crate::look_table::{LookNumber, LookTable, UsedLooks};
use crate::reads::Numbering;
use crate::row::Row;
use blocks::{BYTES_OF_A_BLOCK, Blocks, distance};
use pieces::Piece;
pub use reading::LastRows;
pub use wrapping::{Placed, WrappedRows};

const MOST_LINES: usize = 10_000;
const MOST_BYTES: usize = 4_194_304;
const CELLS_AT_WHICH_A_LINE_IS_FULL: u16 = 16_384;
const LINES_RESERVED_AT_ONCE: usize = 512;
const FEWEST_BYTES_OF_A_GAP_BEFORE_SEVERAL_LINES: usize = BYTES_OF_A_BLOCK / 4;

#[derive(Clone, Copy, Debug)]
struct Line {
    place: u32,
    first_row: u32,
    cells: u16,
    has_characters_of_two_cells: bool,
    was_trimmed: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct EndOfTheText {
    look: LookNumber,
    link: Option<LinkNumber>,
    cells_of_the_last_row: u16,
    look_of_the_gap: LookNumber,
}

#[derive(Debug)]
pub struct History {
    columns: u16,
    blocks: Blocks,
    lines: VecDeque<Line>,
    number_of_the_first_line: u32,
    end_of_the_rows: u32,
    numbering: Numbering,
    number_after_the_last_row: u64,
    end_of_the_text: EndOfTheText,
    last_row_goes_on: bool,
    gave_rows_back: bool,
    gave_lines_for_want_of_memory: bool,
}

impl History {
    pub fn new(columns: u16) -> Self {
        Self {
            columns,
            blocks: Blocks::default(),
            lines: VecDeque::new(),
            number_of_the_first_line: 1,
            end_of_the_rows: 0,
            numbering: Numbering::default(),
            number_after_the_last_row: 0,
            end_of_the_text: EndOfTheText::default(),
            last_row_goes_on: false,
            gave_rows_back: false,
            gave_lines_for_want_of_memory: false,
        }
    }

    pub fn count_of_lines(&self) -> usize {
        self.lines.len()
    }

    pub fn count_of_rows(&self) -> usize {
        self.lines
            .front()
            .map_or(0, |line| distance(line.first_row, self.end_of_the_rows))
    }

    pub fn bytes(&self) -> usize {
        self.blocks.bytes_reserved() + self.lines.capacity() * size_of::<Line>()
    }

    pub fn last_row_goes_on(&self) -> bool {
        self.last_row_goes_on
    }

    pub fn numbering(&self) -> Numbering {
        self.numbering
    }

    pub fn number_after_the_last_row(&self) -> u64 {
        self.number_after_the_last_row
    }

    pub fn number_of_the_oldest_row(&self) -> u64 {
        self.number_after_the_last_row
            .saturating_sub(self.count_of_rows_as_a_number())
    }

    fn count_of_rows_as_a_number(&self) -> u64 {
        u64::try_from(self.count_of_rows()).unwrap_or(u64::MAX)
    }

    fn begin_another_numbering(&mut self) {
        self.numbering = self.numbering.next();
        self.number_after_the_last_row = self.count_of_rows_as_a_number();
    }

    pub fn clear(&mut self) {
        while self.drop_the_oldest_line() {}
        self.lines = VecDeque::new();
        self.blocks.clear();
        self.begin_another_numbering();
    }

    pub fn take(&mut self, row: &Row, looks: &mut LookTable) -> Result<(), TryReserveError> {
        let first_line = self.number_of_the_first_line;
        let taken = self.add(row, looks);
        if self.number_of_the_first_line != first_line {
            looks.note_that_a_look_may_be_unused();
        }
        if taken.is_ok() {
            self.number_after_the_last_row += 1;
            self.note_the_looks_of(row, looks);
        } else {
            self.begin_another_numbering();
        }
        taken
    }

    fn note_the_looks_of(&self, row: &Row, looks: &mut LookTable) {
        let cells = row.cells_before_the_blank_ones();
        if !has_a_look(cells) {
            return;
        }
        let line = self.number_of_the_line(self.lines.len().saturating_sub(1));
        let mut noted = LookNumber::DEFAULT;
        for cell in cells {
            if cell.look() != noted {
                noted = cell.look();
                looks.note_the_last_line(noted, line);
            }
        }
    }

    fn number_of_the_line(&self, index: usize) -> u32 {
        let index = u32::try_from(index).unwrap_or(u32::MAX);
        self.number_of_the_first_line.wrapping_add(index)
    }

    fn drop_the_oldest_line(&mut self) -> bool {
        let is_dropped = self.lines.pop_front().is_some();
        if is_dropped {
            self.number_of_the_first_line = self.number_of_the_first_line.wrapping_add(1);
            self.last_row_goes_on &= !self.lines.is_empty();
            self.blocks.drop_before(self.place_of_the_oldest_line());
        }
        is_dropped
    }

    fn place_of_the_oldest_line(&self) -> u32 {
        self.lines
            .front()
            .map_or(self.blocks.end(), |line| line.place)
    }

    fn make_room_for_a_line(&mut self) -> Result<(), TryReserveError> {
        if self.lines.len() < self.lines.capacity().min(MOST_LINES) {
            return Ok(());
        }
        let more = LINES_RESERVED_AT_ONCE * size_of::<Line>();
        if self.lines.len() < MOST_LINES && self.bytes() + more <= MOST_BYTES {
            match self.lines.try_reserve_exact(LINES_RESERVED_AT_ONCE) {
                Ok(()) => return Ok(()),
                Err(cause) if self.lines.is_empty() => return Err(cause),
                Err(_) => self.gave_lines_for_want_of_memory = true,
            }
        }
        self.drop_the_oldest_line();
        Ok(())
    }

    pub fn gave_lines_for_want_of_memory(&mut self) -> bool {
        mem::take(&mut self.gave_lines_for_want_of_memory)
    }

    pub fn give_room(&mut self) -> bool {
        let bytes = self.bytes();
        while self.bytes() == bytes {
            if !self.drop_the_oldest_line() {
                self.lines = VecDeque::new();
                self.blocks.clear();
                return bytes > 0;
            }
        }
        true
    }

    fn make_room_for_the_last_line(&mut self) -> Result<(), TryReserveError> {
        while self.lines.len() > 1 && self.bytes() + BYTES_OF_A_BLOCK > MOST_BYTES {
            self.drop_the_oldest_line();
        }
        loop {
            let Err(cause) = self.blocks.add_a_block() else {
                return Ok(());
            };
            if self.close_the_gap_before_the_oldest_line() {
                return Ok(());
            }
            if self.lines.len() <= 1 {
                return Err(cause);
            }
            self.gave_lines_for_want_of_memory = true;
            self.drop_the_oldest_line();
        }
    }

    fn close_the_gap_before_the_oldest_line(&mut self) -> bool {
        let fewest = if self.lines.len() <= 1 {
            1
        } else {
            FEWEST_BYTES_OF_A_GAP_BEFORE_SEVERAL_LINES
        };
        self.blocks
            .close_the_gap_before(self.place_of_the_oldest_line(), fewest)
    }

    pub fn reserve_for(&mut self, rows: &[Row]) -> Result<(), TryReserveError> {
        let cells: usize = rows.iter().map(|row| row.cells().len()).sum();
        let full_lines = cells / usize::from(CELLS_AT_WHICH_A_LINE_IS_FULL);
        let ends = rows.iter().filter(|row| !row.ends_softly()).count();
        self.reserve_lines(ends + full_lines + 1)?;
        let bytes: usize = rows.iter().map(writing::most_bytes_of).sum();
        let missing = bytes.saturating_sub(self.blocks.room());
        for _ in 0..missing.div_ceil(BYTES_OF_A_BLOCK) {
            if self.bytes() + BYTES_OF_A_BLOCK > MOST_BYTES {
                break;
            }
            self.blocks.add_a_block()?;
        }
        Ok(())
    }

    fn reserve_lines(&mut self, count: usize) -> Result<(), TryReserveError> {
        let wanted = (self.lines.len() + count).min(MOST_LINES);
        if wanted <= self.lines.capacity() {
            return Ok(());
        }
        let more = (wanted - self.lines.len()).next_multiple_of(LINES_RESERVED_AT_ONCE);
        let bytes_of_the_lines = (self.lines.len() + more) * size_of::<Line>();
        if self.blocks.bytes_reserved() + bytes_of_the_lines > MOST_BYTES {
            return Ok(());
        }
        self.lines.try_reserve_exact(more)
    }

    pub fn holds_the_line(&self, number: u32) -> bool {
        distance(self.number_of_the_first_line, number) < self.lines.len()
    }

    pub fn note_the_last_line_of_each_look(&mut self, looks: &mut LookTable) {
        if !self.gave_rows_back {
            return;
        }
        self.gave_rows_back = false;
        looks.forget_the_last_lines(self.number_of_the_first_line.wrapping_sub(1));
        for index in 0..self.lines.len() {
            let number = self.number_of_the_line(index);
            self.for_each_look_of(index, |look| looks.note_the_last_line(look, number));
        }
    }

    pub fn let_the_oldest_line_go(&mut self, looks: &mut LookTable, used: &UsedLooks) -> bool {
        let number = self.number_of_the_first_line;
        self.for_each_look_of(0, |look| {
            if looks.is_in_no_later_line(look, number) {
                looks.free_when_unused(look, used);
            }
        });
        self.drop_the_oldest_line()
    }

    fn for_each_look_of(&self, line: usize, mut act: impl FnMut(LookNumber)) {
        let mut pieces = self.pieces_of(line, u16::MAX);
        let mut last = LookNumber::DEFAULT;
        while let Some(piece) = pieces.next_piece() {
            let look = match piece {
                Piece::Gap(look) => look,
                Piece::Cell(cell, _) => cell.look(),
            };
            if look != last {
                last = look;
                act(look);
            }
        }
    }
}
