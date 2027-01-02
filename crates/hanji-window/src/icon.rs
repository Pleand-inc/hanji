use std::fmt;
use std::num::TryFromIntError;

use crate::pictures_of_an_icon::{Dot, begin_the_list, describe_the_picture, write_the_picture};

pub const SIDE_OF_THE_PICTURE: u32 = 1_024;
pub const SIDES: [u16; 10] = [16, 20, 24, 30, 32, 36, 40, 48, 64, 256];
pub const SIDE_OF_THE_PICTURE_OF_THE_NOTIFICATIONS: u16 = 256;

const OPAQUE: u8 = 255;
const BYTES_OF_THE_HEAD_OF_AN_ENTRY: u32 = 32;
const BYTES_TO_WHICH_AN_ENTRY_IS_FILLED: usize = 4;
const A_NUMBER_FOLLOWS: u16 = 0xFFFF;
const NEUTRAL_LANGUAGE: u16 = 0;
const KIND_OF_A_PICTURE: u16 = 3;
const KIND_OF_AN_ICON: u16 = 14;
const NUMBER_OF_THE_ICON: u16 = 1;
const FLAGS_OF_A_PICTURE: u16 = 0x1010;
const FLAGS_OF_AN_ICON: u16 = 0x1030;

#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    AnotherSize { width: u32, height: u32 },
    AnotherCountOfDots(usize),
    SeenThrough,
    TooLarge(TryFromIntError),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AnotherSize { width, height } => write!(
                formatter,
                "it has {width} by {height} pixels, and not \
                 {SIDE_OF_THE_PICTURE} by {SIDE_OF_THE_PICTURE}"
            ),
            Self::AnotherCountOfDots(count) => {
                write!(formatter, "it holds {count} dots, and not one a pixel")
            }
            Self::SeenThrough => formatter.write_str("it holds a dot that is not opaque"),
            Self::TooLarge(cause) => write!(formatter, "a number of it is too large: {cause}"),
        }
    }
}

impl From<TryFromIntError> for Failure {
    fn from(cause: TryFromIntError) -> Self {
        Self::TooLarge(cause)
    }
}

pub struct Picture {
    dots: Vec<Dot>,
}

struct Cover {
    first: usize,
    lengths: Vec<u32>,
}

struct Entry {
    kind: u16,
    number: u16,
    flags: u16,
    data: Vec<u8>,
}

impl Picture {
    pub fn of((width, height): (u32, u32), dots: Vec<Dot>) -> Result<Self, Failure> {
        if (width, height) != (SIDE_OF_THE_PICTURE, SIDE_OF_THE_PICTURE) {
            return Err(Failure::AnotherSize { width, height });
        }
        if u32::try_from(dots.len())? != width * height {
            return Err(Failure::AnotherCountOfDots(dots.len()));
        }
        if dots.iter().any(|[.., cover]| *cover != OPAQUE) {
            return Err(Failure::SeenThrough);
        }
        Ok(Self { dots })
    }

    pub fn scaled_to(&self, side: u16) -> Result<Vec<Dot>, Failure> {
        let side = u32::from(side);
        let covers = (0..side)
            .map(|place| Cover::of(place, side))
            .collect::<Result<Vec<_>, _>>()?;
        let rows = covers.iter();
        rows.flat_map(|down| {
            covers
                .iter()
                .map(move |across| self.mean_over(across, down))
        })
        .collect()
    }

    fn mean_over(&self, across: &Cover, down: &Cover) -> Result<Dot, Failure> {
        let area = SIDE_OF_THE_PICTURE * SIDE_OF_THE_PICTURE;
        let mut sums = [0; 3];
        let rows = self.dots.chunks(usize::try_from(SIDE_OF_THE_PICTURE)?);
        for (row, height) in rows.skip(down.first).zip(&down.lengths) {
            for (dot, width) in row.iter().skip(across.first).zip(&across.lengths) {
                for (sum, value) in sums.iter_mut().zip(dot) {
                    *sum += u32::from(*value) * width * height;
                }
            }
        }
        let [red, green, blue] = sums.map(|sum| u8::try_from((sum + area / 2) / area));
        Ok([red?, green?, blue?, OPAQUE])
    }
}

impl Cover {
    fn of(place: u32, side: u32) -> Result<Self, Failure> {
        let start = place * SIDE_OF_THE_PICTURE;
        let end = start + SIDE_OF_THE_PICTURE;
        let first = start / side;
        let lengths = (first..end.div_ceil(side))
            .map(|covered| end.min((covered + 1) * side) - start.max(covered * side))
            .collect();
        Ok(Self {
            first: usize::try_from(first)?,
            lengths,
        })
    }
}

impl Entry {
    const fn before_the_others() -> Self {
        Self {
            kind: 0,
            number: 0,
            flags: 0,
            data: Vec::new(),
        }
    }

    fn write_into(&self, file: &mut Vec<u8>) -> Result<(), Failure> {
        file.extend(u32::try_from(self.data.len())?.to_le_bytes());
        file.extend(BYTES_OF_THE_HEAD_OF_AN_ENTRY.to_le_bytes());
        let kind_and_number = [A_NUMBER_FOLLOWS, self.kind, A_NUMBER_FOLLOWS, self.number];
        file.extend(kind_and_number.into_iter().flat_map(u16::to_le_bytes));
        let version_of_the_data = 0_u32;
        file.extend(version_of_the_data.to_le_bytes());
        let flags_and_language = [self.flags, NEUTRAL_LANGUAGE];
        file.extend(flags_and_language.into_iter().flat_map(u16::to_le_bytes));
        let version_and_characteristics = [0_u32; 2];
        let last_numbers = version_and_characteristics.into_iter();
        file.extend(last_numbers.flat_map(u32::to_le_bytes));
        file.extend(&self.data);
        let filled = file
            .len()
            .next_multiple_of(BYTES_TO_WHICH_AN_ENTRY_IS_FILLED);
        file.resize(filled, 0);
        Ok(())
    }
}

pub fn resource_file_of(picture: &Picture) -> Result<Vec<u8>, Failure> {
    let mut file = Vec::new();
    Entry::before_the_others().write_into(&mut file)?;
    let mut list = Vec::new();
    begin_the_list(&mut list, u16::try_from(SIDES.len())?);
    for (number, side) in (1_u16..).zip(SIDES) {
        describe_the_picture(&mut list, side);
        list.extend(number.to_le_bytes());
        let mut data = Vec::new();
        write_the_picture(&mut data, &picture.scaled_to(side)?, side);
        let entry = Entry {
            kind: KIND_OF_A_PICTURE,
            number,
            flags: FLAGS_OF_A_PICTURE,
            data,
        };
        entry.write_into(&mut file)?;
    }
    let icon = Entry {
        kind: KIND_OF_AN_ICON,
        number: NUMBER_OF_THE_ICON,
        flags: FLAGS_OF_AN_ICON,
        data: list,
    };
    icon.write_into(&mut file)?;
    Ok(file)
}
