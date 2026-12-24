use super::numbers::{character_of, number_of};
use crate::cell::{Cell, Kind};
use crate::link_table::LinkNumber;
use crate::look_table::LookNumber;
use crate::points::Points;
use crate::unicode::cells_alone;

pub const EMPTY: char = '\0';
pub const EMPTY_WITH_A_BACKGROUND: char = '\u{1}';
pub const GAP: char = '\u{2}';
pub const LOOK: char = '\u{3}';
pub const LINK: char = '\u{4}';
pub const NO_LINK: char = '\u{5}';
pub const SHAPE: char = '\u{6}';
pub const EMPTY_WITH_A_LOOK_ALONE: char = '\u{7}';
pub const GAP_AT_ANOTHER_WIDTH: u8 = 0x08;

const BITS_OF_A_PART_OF_A_LINK: u32 = 15;
const PART_OF_A_LINK: u64 = 0x7FFF;
const ANOTHER_PART_FOLLOWS: u16 = 0x8000;
const TWO_CELLS: u8 = 0x10;
const FURTHER_POINTS: u8 = 0x0F;

pub fn cells_in_the_text(character: char) -> u16 {
    if character.is_ascii() {
        1
    } else {
        u16::from(cells_alone(character))
    }
}

pub fn cells_of_the_kind(kind: Kind) -> u16 {
    match kind {
        Kind::Empty | Kind::OneCell => 1,
        Kind::FirstOfTwo => 2,
        Kind::SecondOfTwo => 0,
    }
}

pub fn shape_of(cell: Cell) -> char {
    let cells = if cell.kind() == Kind::FirstOfTwo {
        TWO_CELLS
    } else {
        0
    };
    char::from(cells | (cell.further_points() & FURTHER_POINTS))
}

pub fn parts_of_a_link(link: LinkNumber) -> impl Iterator<Item = char> {
    let mut left = Some(link.number());
    std::iter::from_fn(move || {
        let number = left?;
        let part = u16::try_from(number & PART_OF_A_LINK).unwrap_or_default();
        let rest = number >> BITS_OF_A_PART_OF_A_LINK;
        left = (rest != 0).then_some(rest);
        Some(character_of(if rest == 0 {
            part
        } else {
            part | ANOTHER_PART_FOLLOWS
        }))
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Piece {
    Gap(LookNumber),
    Cell(Cell, Option<LinkNumber>),
}

impl Piece {
    pub fn look_of_a_gap(self) -> LookNumber {
        match self {
            Self::Gap(look) => look,
            Self::Cell(..) => LookNumber::DEFAULT,
        }
    }
}

#[derive(Debug)]
pub struct Pieces<Bytes> {
    bytes: Bytes,
    bytes_read: u32,
    cells_left: u16,
    further_points_left: u8,
    look: LookNumber,
    link: Option<LinkNumber>,
    ends_with_a_cell_of_the_line: bool,
}

impl<Bytes: Iterator<Item = u8>> Pieces<Bytes> {
    pub fn new(bytes: Bytes, cells: u16) -> Self {
        Self {
            bytes,
            bytes_read: 0,
            cells_left: cells,
            further_points_left: 0,
            look: LookNumber::DEFAULT,
            link: None,
            ends_with_a_cell_of_the_line: false,
        }
    }

    pub fn ends_with_a_cell_of_the_line(&self) -> bool {
        self.ends_with_a_cell_of_the_line
    }

    pub fn look(&self) -> LookNumber {
        self.look
    }

    pub fn link(&self) -> Option<LinkNumber> {
        self.link
    }

    pub fn next_piece(&mut self) -> Option<Piece> {
        self.bytes_after_the_last_piece();
        loop {
            match self.next_character()? {
                LOOK => self.look = LookNumber::of(number_of(self.next_character()?)),
                LINK => self.link = self.next_link(),
                NO_LINK => self.link = None,
                GAP => return Some(Piece::Gap(self.look)),
                character if character == char::from(GAP_AT_ANOTHER_WIDTH) => {}
                EMPTY => return self.cell_behind_the_line(LookNumber::DEFAULT),
                EMPTY_WITH_A_LOOK_ALONE => return self.cell_behind_the_line(self.look),
                EMPTY_WITH_A_BACKGROUND => return self.cell(Cell::empty(self.look), None),
                SHAPE => {
                    let shape = self.next_character()?;
                    let first = self.next_character()?;
                    return self.shaped_cell(first, u8::try_from(shape).unwrap_or_default());
                }
                first if cells_in_the_text(first) == 2 => {
                    return self.cell(Cell::first_of_two(first, self.look), self.link);
                }
                first => return self.cell(Cell::of_one(first, self.look), self.link),
            }
        }
    }

    fn shaped_cell(&mut self, first: char, shape: u8) -> Option<Piece> {
        let mut cell = if shape & TWO_CELLS == 0 {
            Cell::of_one(first, self.look)
        } else {
            Cell::first_of_two(first, self.look)
        };
        self.further_points_left = shape & FURTHER_POINTS;
        cell.take_further_points(self.further_points_left);
        self.cell(cell, self.link)
    }

    fn cell(&mut self, cell: Cell, link: Option<LinkNumber>) -> Option<Piece> {
        self.cells_left = self
            .cells_left
            .checked_sub(cells_of_the_kind(cell.kind()))?;
        self.ends_with_a_cell_of_the_line = true;
        Some(Piece::Cell(cell, link))
    }

    fn cell_behind_the_line(&mut self, look: LookNumber) -> Option<Piece> {
        let piece = self.cell(Cell::empty(look), None);
        self.ends_with_a_cell_of_the_line = false;
        piece
    }

    pub fn cells_up_to_the_last_of_the_line(mut self) -> u16 {
        let mut cells = 0;
        let mut cells_of_the_line = 0;
        while let Some(piece) = self.next_piece() {
            if let Piece::Cell(cell, _) = piece {
                cells += cells_of_the_kind(cell.kind());
            }
            if self.ends_with_a_cell_of_the_line {
                cells_of_the_line = cells;
            }
        }
        cells_of_the_line
    }

    pub fn further_points(&mut self) -> Points {
        let mut points = Points::default();
        while let Some(point) = self.next_further_point() {
            points.push(point);
        }
        points
    }

    pub fn bytes_after_the_last_piece(&mut self) -> u32 {
        while self.next_further_point().is_some() {}
        self.bytes_read
    }

    fn next_further_point(&mut self) -> Option<char> {
        self.further_points_left = self.further_points_left.checked_sub(1)?;
        self.next_character()
    }

    fn next_link(&mut self) -> Option<LinkNumber> {
        let mut number = 0;
        let mut shift = 0;
        loop {
            let part = number_of(self.next_character()?);
            number |= u64::from(part & !ANOTHER_PART_FOLLOWS)
                .checked_shl(shift)
                .unwrap_or_default();
            shift += BITS_OF_A_PART_OF_A_LINK;
            if part & ANOTHER_PART_FOLLOWS == 0 {
                return LinkNumber::of(number);
            }
        }
    }

    fn next_character(&mut self) -> Option<char> {
        let first = self.next_byte()?;
        let (further_bytes, bits) = match first {
            0x00..=0x7F => return Some(char::from(first)),
            0x80..=0xDF => (1, first & 0x1F),
            0xE0..=0xEF => (2, first & 0x0F),
            0xF0..=0xFF => (3, first & 0x07),
        };
        let mut code = u32::from(bits);
        for _ in 0..further_bytes {
            code = code << 6 | u32::from(self.next_byte()? & 0x3F);
        }
        char::from_u32(code)
    }

    fn next_byte(&mut self) -> Option<u8> {
        let byte = self.bytes.next()?;
        self.bytes_read = self.bytes_read.wrapping_add(1);
        Some(byte)
    }
}
