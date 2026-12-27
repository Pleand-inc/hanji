use hanji_configuration::pipe::picture::Field;
use windows_canvas::{Brush, DrawingSession, Vector2};
use windows_text::{TextLayout, Trimming};

use super::super::faces::Faces;
use super::{drawn, placed};
use crate::lines::field::{EndsOfTheParts, PlacesInAField};

const WIDER_THAN_ANY_FIELD: f32 = 10_000.0;

pub fn draw_a_field(field: &Field, faces: &Faces, (session, brush): (&DrawingSession<'_>, &Brush)) {
    let room = placed(field.area);
    let format = faces
        .format_of_a_label(field.look)
        .with_trimming(Trimming::None);
    let laid = |text: &str| {
        let height = (room.bottom - room.top).max(0.0);
        TextLayout::new(text, &format, WIDER_THAN_ANY_FIELD, height)
    };
    let end_of = |text: &str| laid(text).metrics().width_including_trailing_whitespace;
    let until_the_composition = [field.before.as_str(), &field.selected].concat();
    let until_the_cursor = [until_the_composition.as_str(), &field.composition].concat();
    let places = PlacesInAField::of(
        field.area,
        EndsOfTheParts {
            before: end_of(&field.before),
            selected: end_of(&until_the_composition),
            composition: end_of(&until_the_cursor),
        },
    );
    let mut whole = laid(&[until_the_cursor.as_str(), &field.after].concat());
    if !field.composition.is_empty() {
        whole.set_underline(until_the_composition.len()..until_the_cursor.len(), true);
    }
    session.with_clip(&room, || {
        brush.set_color(drawn(field.color_of_the_selection));
        session.fill_rect(&placed(places.selection), brush);
        brush.set_color(drawn(field.color));
        let corner = Vector2::new(places.start_of_the_text.round(), room.top);
        session.draw_text_layout(corner, &whole, brush);
        brush.set_color(drawn(field.color_of_the_cursor));
        session.fill_rect(&placed(places.cursor), brush);
    });
}
