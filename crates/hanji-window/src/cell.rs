use hanji_configuration::pipe::shape::Size;
use hanji_configuration::whole_numbers::nearest_whole;

use crate::extent::Extent;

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

impl Cell {
    #[must_use]
    pub fn in_points(self, scale: f32) -> Size {
        Extent {
            width: self.width,
            height: self.height,
        }
        .in_points(scale)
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
