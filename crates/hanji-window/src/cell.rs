use hanji_configuration::pipe::shape::Size;
use hanji_configuration::whole_numbers::nearest_whole;

use crate::extent::Extent;

const PART_OF_THE_SIZE_THAT_A_WIDE_LETTER_REACHES_UP: f32 = 0.88;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FaceFacts {
    pub units_of_the_size: u16,
    pub ascent: u16,
    pub descent: u16,
    pub gap: i16,
    pub advance: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell {
    pub width: u16,
    pub height: u16,
    pub baseline: u16,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fitting {
    pub scaling: f32,
    pub offset: f32,
    pub lowering: f32,
}

impl Fitting {
    pub const AS_IT_IS: Self = Self {
        scaling: 1.0,
        offset: 0.0,
        lowering: 0.0,
    };
}

impl Cell {
    #[must_use]
    pub fn in_points(self, scale: f32) -> Size {
        Extent {
            width: self.width,
            height: self.height,
        }
        .in_points(scale)
    }

    #[must_use]
    pub fn fitting(self, (width, cells): (f32, u8), size: f32) -> Fitting {
        let room = f32::from(cells) * f32::from(self.width);
        if width > room + 1.0 {
            return Fitting {
                scaling: room / width,
                ..Fitting::AS_IT_IS
            };
        }
        if cells < 2 || width >= room {
            return Fitting::AS_IT_IS;
        }
        let scaling = (room / width).min(f32::from(self.height) / size);
        let drawn_size = size * scaling;
        let reach_up = PART_OF_THE_SIZE_THAT_A_WIDE_LETTER_REACHES_UP * drawn_size;
        let above_the_row = reach_up - f32::from(self.baseline);
        let below_the_row =
            drawn_size - reach_up - (f32::from(self.height) - f32::from(self.baseline));
        Fitting {
            scaling,
            offset: (room - width * scaling) / 2.0,
            lowering: (above_the_row.max(0.0) - below_the_row.max(0.0)).round(),
        }
    }
}

impl FaceFacts {
    fn part_of_the_size(self, units: f32) -> f32 {
        units / f32::from(self.units_of_the_size)
    }

    #[must_use]
    pub fn ascent_at(self, size: f32) -> f32 {
        self.part_of_the_size(f32::from(self.ascent)) * size
    }

    #[must_use]
    pub fn height_of_the_letters_at(self, size: f32) -> f32 {
        self.part_of_the_size(f32::from(self.ascent) + f32::from(self.descent)) * size
    }

    #[must_use]
    pub fn height_of_a_line_at(self, size: f32) -> f32 {
        self.height_of_the_letters_at(size) + self.gap_at(size)
    }

    fn gap_at(self, size: f32) -> f32 {
        self.part_of_the_size(f32::from(self.gap)) * size
    }

    #[must_use]
    pub fn cell_at(self, size: f32) -> Cell {
        let advance = self.part_of_the_size(f32::from(self.advance)) * size;
        Cell {
            width: nearest_whole(advance).max(1),
            height: nearest_whole(self.height_of_a_line_at(size).ceil()).max(1),
            baseline: nearest_whole(self.ascent_at(size) + self.gap_at(size) / 2.0),
        }
    }
}
