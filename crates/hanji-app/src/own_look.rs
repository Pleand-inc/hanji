use hanji_configuration::contrast::{LEAST_CONTRAST_OF_A_TEXT, contrast_of};
use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::picture::{TextAlign, TextLook};
use hanji_configuration::pipe::shape::{Area, Color};
use hanji_configuration::terminal::colors::{Colors, Rgb};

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
const PART_OF_THE_WORDS_UNDER_THE_POINTER: f32 = 0.15;
const PART_OF_THE_WORDS_IN_WHAT_IS_PRESSED: f32 = 0.2;
const PART_OF_THE_WORDS_IN_A_PRESSED_FIRST_CHOICE: f32 = 0.25;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Touch {
    AtRest,
    UnderThePointer,
    Pressed,
}

impl Touch {
    #[must_use]
    pub fn of(number: u32, touched: Option<(u32, Self)>) -> Self {
        touched
            .filter(|(other, _)| *other == number)
            .map_or(Self::AtRest, |(_, touch)| touch)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct GroundsOfATouch {
    under_the_pointer: Option<Color>,
    pressed: Option<Color>,
}

impl GroundsOfATouch {
    fn under((words, ground): (Rgb, Rgb), part_in_what_is_pressed: f32) -> Self {
        let mixed = |part: f32| {
            let mix = ground.mixed_with(words, part).opaque();
            (contrast_of(words.opaque(), mix) >= LEAST_CONTRAST_OF_A_TEXT).then_some(mix)
        };
        let under_the_pointer = mixed(PART_OF_THE_WORDS_UNDER_THE_POINTER);
        Self {
            under_the_pointer,
            pressed: mixed(part_in_what_is_pressed).or(under_the_pointer),
        }
    }

    const fn of(self, touch: Touch) -> Option<Color> {
        match touch {
            Touch::AtRest => None,
            Touch::UnderThePointer => self.under_the_pointer,
            Touch::Pressed => self.pressed,
        }
    }
}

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
    pub selection: Color,
    pub at_rest: Color,
    grounds: GroundsOfATouch,
    grounds_of_a_first_choice: GroundsOfATouch,
}

impl OwnLook {
    #[must_use]
    pub fn of(colors: &Colors) -> Self {
        let text = colors.text.opaque();
        let mixed = |part: f32| colors.background.mixed_with(colors.text, part).opaque();
        let surface = mixed(PART_OF_THE_TEXT_IN_A_SURFACE);
        let chosen = mixed(PART_OF_THE_TEXT_IN_WHAT_IS_CHOSEN);
        let quiet = mixed(PART_OF_THE_TEXT_IN_A_QUIET_ONE);
        let grounds = GroundsOfATouch::under(
            (colors.text, colors.background),
            PART_OF_THE_WORDS_IN_WHAT_IS_PRESSED,
        );
        let can_be_read = [surface, chosen]
            .into_iter()
            .chain(grounds.under_the_pointer)
            .chain(grounds.pressed)
            .all(|ground| contrast_of(quiet, ground) >= LEAST_CONTRAST_OF_A_TEXT);
        Self {
            text,
            quiet_text: if can_be_read { quiet } else { text },
            background: colors.background.opaque(),
            surface,
            edge: mixed(PART_OF_THE_TEXT_IN_AN_EDGE),
            chosen,
            selection: colors.selection.opaque(),
            at_rest: colors.text.halfway_to(colors.background).opaque(),
            grounds,
            grounds_of_a_first_choice: GroundsOfATouch::under(
                (colors.background, colors.text),
                PART_OF_THE_WORDS_IN_A_PRESSED_FIRST_CHOICE,
            ),
        }
    }

    #[must_use]
    pub const fn ground_of(&self, touch: Touch) -> Option<Color> {
        self.grounds.of(touch)
    }

    #[must_use]
    pub fn ground_of_a_first_choice(&self, touch: Touch) -> Color {
        self.grounds_of_a_first_choice
            .of(touch)
            .unwrap_or(self.text)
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
    pub fn button(
        &self,
        (area, title): (Area, &str),
        (emphasis, touch): (Emphasis, Touch),
    ) -> Vec<Shape> {
        let filled_with = |color: Color| Shape::Fill {
            area,
            radius: RADIUS_OF_A_BUTTON,
            color,
        };
        let (ground, edge, color) = match emphasis {
            Emphasis::FirstChoice => {
                let ground = self.ground_of_a_first_choice(touch);
                (Some(ground), None, self.background)
            }
            Emphasis::FirstChoiceAtRest => (Some(self.at_rest), None, self.background),
            Emphasis::OtherChoice => {
                let edge = self.outline_of(area, RADIUS_OF_A_BUTTON);
                (self.ground_of(touch), Some(edge), self.text)
            }
        };
        let words = Shape::Text {
            area,
            look: plain_text(POINTS_OF_A_SMALL_TEXT),
            align: TextAlign::Center,
            color,
            text: title.to_owned(),
        };
        ground
            .map(filled_with)
            .into_iter()
            .chain(edge)
            .chain([words])
            .collect()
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
