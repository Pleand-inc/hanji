use hanji_configuration::pipe::shape::Area;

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
    pub input: Area,
    pub cursor: Area,
}

impl PlacesInAField {
    #[must_use]
    pub fn of(area: Area, ends: EndsOfTheParts, width_of_the_cursor: f32) -> Self {
        let end_of_the_cursor = ends.composition + width_of_the_cursor;
        let start_of_the_text = area.x - (end_of_the_cursor - area.width).max(0.0);
        Self {
            start_of_the_text,
            selection: Area {
                x: start_of_the_text + ends.before,
                width: ends.selected - ends.before,
                ..area
            },
            input: Area {
                x: start_of_the_text + ends.selected,
                width: width_of_the_cursor,
                ..area
            },
            cursor: Area {
                x: start_of_the_text + ends.composition,
                width: width_of_the_cursor,
                ..area
            },
        }
    }

    #[must_use]
    pub fn line_under_the_composition(&self, thickness: f32) -> Area {
        Area {
            x: self.input.x,
            y: self.input.y + self.input.height - thickness,
            width: self.cursor.x - self.input.x,
            height: thickness,
        }
    }
}
