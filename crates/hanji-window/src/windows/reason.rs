use hanji_configuration::pipe::shape::Area;
use windows_canvas::{ColorF, DrawingSession, Rect, Result, RoundedRect};
use windows_text::{ParagraphAlignment, TextAlignment};

use super::faces::format_of_the_interface;
use crate::missing_app::{MissingApp, PlacesOfTheReason, TITLE_OF_THE_BUTTON};

const SIZE_OF_THE_LETTERS: f32 = 15.0;
const RADIUS_OF_THE_BUTTON: f32 = 6.0;
const COLOR_OF_THE_LETTERS: ColorF = ColorF::from_rgb8(0xE6, 0xE6, 0xE6);
const GROUND_WITHOUT_A_PICTURE: ColorF = ColorF::from_rgb8(0x1E, 0x1E, 0x1E);

pub fn draw_the_ground(session: &DrawingSession<'_>) {
    session.clear(GROUND_WITHOUT_A_PICTURE);
}

pub fn draw_the_reason_of(
    missing: MissingApp,
    session: &DrawingSession<'_>,
    (places, scale): (PlacesOfTheReason, f32),
) -> Result<()> {
    draw_the_ground(session);
    let Some(reason) = missing.reason() else {
        return Ok(());
    };
    let format = format_of_the_interface(SIZE_OF_THE_LETTERS * scale, false)
        .with_alignment(TextAlignment::Center)
        .with_paragraph_alignment(ParagraphAlignment::Center);
    let light = session.create_solid_brush(COLOR_OF_THE_LETTERS)?;
    session.draw_text(reason, &format, &in_pixels(places.text, scale), &light);
    if let Some(button) = places.button {
        let button = in_pixels(button, scale);
        let dark = session.create_solid_brush(GROUND_WITHOUT_A_PICTURE)?;
        let rounded = RoundedRect::uniform(button, RADIUS_OF_THE_BUTTON * scale);
        session.fill_rounded_rect(&rounded, &light);
        session.draw_text(TITLE_OF_THE_BUTTON, &format, &button, &dark);
    }
    Ok(())
}

fn in_pixels(area: Area, scale: f32) -> Rect {
    Rect::new(
        area.x * scale,
        area.y * scale,
        (area.x + area.width) * scale,
        (area.y + area.height) * scale,
    )
}
