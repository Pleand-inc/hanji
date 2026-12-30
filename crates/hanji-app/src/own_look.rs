use hanji_configuration::contrast::{LEAST_CONTRAST_OF_A_TEXT, contrast_of};
use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::picture::{TextAlign, TextLook};
use hanji_configuration::pipe::shape::{Area, Color};
use hanji_configuration::terminal::colors::Colors;

pub const POINTS_OF_A_TITLE: f32 = 16.0;
pub const POINTS_OF_A_TEXT: f32 = 13.0;
pub const POINTS_OF_A_SMALL_TEXT: f32 = 12.0;
pub const HEIGHT_OF_A_BUTTON: f32 = 28.0;
pub const LEAST_WIDTH_OF_A_BUTTON: f32 = 56.0;
pub const LEAST_HEIGHT_OF_A_ROW: f32 = 46.0;
pub const RADIUS_OF_A_BUTTON: f32 = 6.0;
pub const RADIUS_OF_A_SURFACE: f32 = 10.0;
pub const BLANK_BETWEEN_THE_BUTTONS: f32 = 8.0;
pub const THICKNESS_OF_AN_EDGE: f32 = 1.0;

const PART_OF_THE_TEXT_IN_A_QUIET_ONE: f32 = 0.75;
const PART_OF_THE_TEXT_IN_AN_EDGE: f32 = 0.2;
const PART_OF_THE_TEXT_IN_A_SURFACE: f32 = 0.03;
const PART_OF_THE_TEXT_IN_WHAT_IS_CHOSEN: f32 = 0.1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Emphasis {
    FirstChoice,
    FirstChoiceAtRest,
    OtherChoice,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OwnLook {
    pub text: Color,
    pub quiet_text: Color,
    pub background: Color,
    pub surface: Color,
    pub edge: Color,
    pub chosen: Color,
    pub at_rest: Color,
}

impl OwnLook {
    #[must_use]
    pub fn of(colors: &Colors) -> Self {
        let text = colors.text.opaque();
        let mixed = |part: f32| colors.background.mixed_with(colors.text, part).opaque();
        let surface = mixed(PART_OF_THE_TEXT_IN_A_SURFACE);
        let chosen = mixed(PART_OF_THE_TEXT_IN_WHAT_IS_CHOSEN);
        let quiet = mixed(PART_OF_THE_TEXT_IN_A_QUIET_ONE);
        let can_be_read = [surface, chosen]
            .into_iter()
            .all(|ground| contrast_of(quiet, ground) >= LEAST_CONTRAST_OF_A_TEXT);
        Self {
            text,
            quiet_text: if can_be_read { quiet } else { text },
            background: colors.background.opaque(),
            surface,
            edge: mixed(PART_OF_THE_TEXT_IN_AN_EDGE),
            chosen,
            at_rest: colors.text.halfway_to(colors.background).opaque(),
        }
    }

    #[must_use]
    pub const fn outline_of(&self, area: Area, radius: f32) -> Shape {
        Shape::Outline {
            area,
            radius,
            color: self.edge,
            thickness: THICKNESS_OF_AN_EDGE,
        }
    }

    #[must_use]
    pub fn sheet(&self, area: Area) -> Vec<Shape> {
        let radius = RADIUS_OF_A_SURFACE;
        vec![
            Shape::Fill {
                area,
                radius,
                color: self.background,
            },
            self.outline_of(area, radius),
        ]
    }

    #[must_use]
    pub fn button(&self, (area, title): (Area, &str), emphasis: Emphasis) -> Vec<Shape> {
        let filled_with = |color: Color| Shape::Fill {
            area,
            radius: RADIUS_OF_A_BUTTON,
            color,
        };
        let (ground, color) = match emphasis {
            Emphasis::FirstChoice => (filled_with(self.text), self.background),
            Emphasis::FirstChoiceAtRest => (filled_with(self.at_rest), self.background),
            Emphasis::OtherChoice => (self.outline_of(area, RADIUS_OF_A_BUTTON), self.text),
        };
        let words = Shape::Text {
            area,
            look: plain_text(POINTS_OF_A_SMALL_TEXT),
            align: TextAlign::Center,
            color,
            text: title.to_owned(),
        };
        vec![ground, words]
    }
}

#[must_use]
pub const fn plain_text(size: f32) -> TextLook {
    TextLook {
        is_in_the_font_of_the_terminal: false,
        is_bold: false,
        size,
    }
}

#[must_use]
pub const fn bold_text(size: f32) -> TextLook {
    TextLook {
        is_bold: true,
        ..plain_text(size)
    }
}

#[must_use]
pub fn line_of_text((area, text): (Area, &str), (look, color): (TextLook, Color)) -> Shape {
    Shape::Text {
        area,
        look,
        align: TextAlign::Start,
        color,
        text: text.to_owned(),
    }
}
