use hanji_configuration::pipe::shape::Size;
use windows_canvas::{ColorF, DrawingSession, Rect, Result};
use windows_text::{ParagraphAlignment, TextAlignment};

use super::faces::format_of_the_interface;
use crate::missing_app::REASON_OF_A_MISSING_APP;

const SIZE_OF_THE_LETTERS: f32 = 15.0;
const COLOR_OF_THE_LETTERS: ColorF = ColorF::from_rgb8(0xE6, 0xE6, 0xE6);
pub const GROUND_WITHOUT_A_PICTURE: ColorF = ColorF::from_rgb8(0x1E, 0x1E, 0x1E);

pub fn draw_the_reason_of_a_missing_app(
    session: &DrawingSession<'_>,
    window: Size,
    scale: f32,
) -> Result<()> {
    let format = format_of_the_interface(SIZE_OF_THE_LETTERS * scale, false)
        .with_alignment(TextAlignment::Center)
        .with_paragraph_alignment(ParagraphAlignment::Center);
    let brush = session.create_solid_brush(COLOR_OF_THE_LETTERS)?;
    let whole = Rect::new(0.0, 0.0, window.width * scale, window.height * scale);
    session.clear(GROUND_WITHOUT_A_PICTURE);
    session.draw_text(REASON_OF_A_MISSING_APP, &format, &whole, &brush);
    Ok(())
}
