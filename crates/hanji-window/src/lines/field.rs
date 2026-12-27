use hanji_configuration::pipe::shape::Area;

use super::POINTS_OF_A_THIN_CURSOR;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct EndsOfTheParts {
    pub before: f32,
    pub selected: f32,
    pub composition: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PlacesInAField {
    pub start_of_the_text: f32,
    pub selection: Area,
    pub cursor: Area,
}

impl PlacesInAField {
    #[must_use]
    pub fn of(area: Area, ends: EndsOfTheParts) -> Self {
        let end_of_the_cursor = ends.composition + POINTS_OF_A_THIN_CURSOR;
        let start_of_the_text = area.x - (end_of_the_cursor - area.width).max(0.0);
        Self {
            start_of_the_text,
            selection: Area {
                x: start_of_the_text + ends.before,
                width: ends.selected - ends.before,
                ..area
            },
            cursor: Area {
                x: start_of_the_text + ends.composition,
                width: POINTS_OF_A_THIN_CURSOR,
                ..area
            },
        }
    }
}
