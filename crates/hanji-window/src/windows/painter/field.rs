use hanji_configuration::pipe::picture::Field;
use hanji_configuration::pipe::shape::Area;
use windows_canvas::{Brush, DrawingSession, Vector2};
use windows_text::Trimming;

use super::super::faces::{Faces, Lettering};
use super::{drawn, placed_in_pixels};
use crate::lines::field::{EndsOfTheParts, PlacesInAField};
use crate::scale::{area_on_whole_pixels, whole_pixels_in, whole_pixels_of};

const WIDER_THAN_ANY_FIELD: f32 = 10_000.0;
const POINTS_OF_A_LINE: f32 = 1.0;
const POINTS_OF_THE_CURSOR: f32 = 1.0;

pub fn draw_a_field(
    field: &Field,
    faces: &Faces,
    (session, brush): (&DrawingSession<'_>, &Brush),
) -> Area {
    let area = area_on_whole_pixels(field.area, faces.scale);
    let room = placed_in_pixels(area);
    let format = faces
        .format_of_a_label(field.look)
        .with_trimming(Trimming::None);
    let lettering = Lettering::of(field.look);
    let laid = |text: &str| {
        faces.laid(
            (text, lettering),
            (&format, WIDER_THAN_ANY_FIELD, area.height),
        )
    };
    let end_of = |text: &str| laid(text).metrics().width_including_trailing_whitespace;
    let until_the_composition = [field.before.as_str(), &field.selected].concat();
    let until_the_text_after = [until_the_composition.as_str(), &field.composition].concat();
    let end_before_the_text_after = end_of(&until_the_text_after);
    let end_of_the_text_before = end_of(&field.before);
    let places = PlacesInAField::of(
        area,
        EndsOfTheParts {
            before: end_of_the_text_before,
            selected: end_of(&until_the_composition),
            composition: end_before_the_text_after,
            cursor: if field.has_the_cursor_before_the_selection {
                end_of_the_text_before
            } else {
                end_before_the_text_after
            },
        },
        whole_pixels_in(POINTS_OF_THE_CURSOR, faces.scale),
    );
    let line = places.line_under_the_composition(whole_pixels_of(POINTS_OF_A_LINE, faces.scale));
    let whole = laid(&[until_the_text_after.as_str(), &field.after].concat());
    session.with_clip(&room, || {
        brush.set_color(drawn(field.color_of_the_selection));
        session.fill_rect(&placed_in_pixels(places.selection), brush);
        brush.set_color(drawn(field.color));
        let corner = Vector2::new(places.start_of_the_text, room.top);
        session.draw_text_layout(corner, &whole, brush);
        session.fill_rect(&placed_in_pixels(line), brush);
        brush.set_color(drawn(field.color_of_the_cursor));
        session.fill_rect(&placed_in_pixels(places.cursor), brush);
    });
    places.input
}
