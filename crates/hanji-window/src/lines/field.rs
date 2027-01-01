use hanji_configuration::pipe::shape::Area;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct EndsOfTheParts {
    pub before: f32,
    pub selected: f32,
    pub composition: f32,
    pub cursor: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PlacesInAField {
    pub start_of_the_text: f32,
    pub selection: Area,
    pub composition: Area,
    pub input: Area,
    pub cursor: Area,
}

impl PlacesInAField {
    #[must_use]
    pub fn of(area: Area, ends: EndsOfTheParts, width_of_the_cursor: f32) -> Self {
        let end_of_the_cursor = ends.cursor + width_of_the_cursor;
        let start_of_the_text = area.x - (end_of_the_cursor - area.width).max(0.0);
        Self {
            start_of_the_text,
            selection: Area {
                x: start_of_the_text + ends.before,
                width: ends.selected - ends.before,
                ..area
            },
            composition: Area {
                x: start_of_the_text + ends.selected,
                width: ends.composition - ends.selected,
                ..area
            },
            input: Area {
                x: start_of_the_text + ends.selected.min(ends.cursor),
                width: width_of_the_cursor,
                ..area
            },
            cursor: Area {
                x: start_of_the_text + ends.cursor,
                width: width_of_the_cursor,
                ..area
            },
        }
    }

    #[must_use]
    pub fn line_under_the_composition(&self, thickness: f32) -> Area {
        Area {
            y: self.composition.y + self.composition.height - thickness,
            height: thickness,
            ..self.composition
        }
    }
}
