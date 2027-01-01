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
        let start_of_the_text = area.x - (end_of_the_cursor - area.width).max(0.0).floor();
        let pixel_of = |end: f32| (start_of_the_text + end).floor();
        let between = |start: f32, end: f32| Area {
            x: pixel_of(start),
            width: pixel_of(end) - pixel_of(start),
            ..area
        };
        let thin_at = |end: f32| Area {
            x: pixel_of(end),
            width: width_of_the_cursor,
            ..area
        };
        Self {
            start_of_the_text,
            selection: between(ends.before, ends.selected),
            composition: between(ends.selected, ends.composition),
            input: thin_at(ends.selected.min(ends.cursor)),
            cursor: thin_at(ends.cursor),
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
