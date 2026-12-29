use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::elements::{Element, ElementKind};
use hanji_configuration::pipe::picture::{TextAlign, TextLook};
use hanji_configuration::pipe::shape::{Area, Color, Point};
use hanji_configuration::terminal::colors::Colors;

const ENDS_OF_A_SENTENCE: [&str; 2] = [". ", "? "];
const POINTS_OF_THE_TEXT: f32 = 14.0;
const WIDEST_TEXT: f32 = 560.0;
const BLANK_AROUND_THE_TEXT: f32 = 24.0;
const BLANK_BETWEEN_THE_LINES: f32 = 4.0;
const BLANK_ABOVE_THE_BUTTONS: f32 = 16.0;
const BLANK_BETWEEN_THE_BUTTONS: f32 = 8.0;
const WIDTH_OF_A_BUTTON: f32 = 88.0;
const HEIGHT_OF_A_BUTTON: f32 = 32.0;
const BLANK_IN_A_BUTTON: f32 = 15.0;
const RADIUS: f32 = 6.0;
const THICKNESS_OF_THE_EDGE: f32 = 1.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BlockButton {
    pub number: u32,
    pub title: &'static str,
    pub is_the_first_choice: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Block {
    pub number_of_the_text: u32,
    pub text: String,
    pub buttons: Vec<BlockButton>,
    pub covers_what_is_below: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub struct PlacedBlock {
    block: Block,
    whole: Area,
    lines: Vec<(Area, String)>,
    buttons: Vec<(Area, BlockButton)>,
}

fn lines_of(text: &str) -> Vec<String> {
    let first_end = ENDS_OF_A_SENTENCE
        .iter()
        .filter_map(|end| Some(text.find(end)? + 1))
        .min();
    let Some((first, second)) = first_end.and_then(|end| text.split_at_checked(end)) else {
        return vec![text.to_owned()];
    };
    vec![first.to_owned(), second.trim_start().to_owned()]
}

fn line_of_text(area: Area, color: Color, text: &str) -> Shape {
    Shape::Text {
        area,
        look: TextLook {
            is_in_the_font_of_the_terminal: false,
            is_bold: false,
            size: POINTS_OF_THE_TEXT,
        },
        align: TextAlign::Start,
        color,
        text: text.to_owned(),
    }
}

impl Block {
    #[must_use]
    pub fn within(self, area: Area, height_of_a_line_of_one_point: f32) -> PlacedBlock {
        let texts = lines_of(&self.text);
        let line = height_of_a_line_of_one_point * POINTS_OF_THE_TEXT;
        let step = line + BLANK_BETWEEN_THE_LINES;
        let height_of_the_texts = texts.iter().map(|_| step).sum::<f32>() - BLANK_BETWEEN_THE_LINES;
        let height_of_the_buttons = if self.buttons.is_empty() {
            0.0
        } else {
            BLANK_ABOVE_THE_BUTTONS + HEIGHT_OF_A_BUTTON
        };
        let height = height_of_the_texts + height_of_the_buttons;
        let width = (area.width - 2.0 * BLANK_AROUND_THE_TEXT).clamp(0.0, WIDEST_TEXT);
        let first = Area {
            x: area.x + (area.width - width) / 2.0,
            y: area.y + (area.height - height).max(0.0) / 2.0,
            width,
            height: line,
        };
        let mut y = first.y;
        let mut lines = Vec::new();
        for text in texts {
            lines.push((Area { y, ..first }, text));
            y += step;
        }
        let mut button = Area {
            x: first.x,
            y: first.y + height_of_the_texts + BLANK_ABOVE_THE_BUTTONS,
            width: WIDTH_OF_A_BUTTON,
            height: HEIGHT_OF_A_BUTTON,
        };
        let mut buttons = Vec::new();
        for held in &self.buttons {
            buttons.push((button, *held));
            button.x += WIDTH_OF_A_BUTTON + BLANK_BETWEEN_THE_BUTTONS;
        }
        PlacedBlock {
            whole: Area {
                x: first.x - BLANK_AROUND_THE_TEXT,
                y: first.y - BLANK_AROUND_THE_TEXT,
                width: width + 2.0 * BLANK_AROUND_THE_TEXT,
                height: height + 2.0 * BLANK_AROUND_THE_TEXT,
            },
            lines,
            buttons,
            block: self,
        }
    }
}

impl PlacedBlock {
    #[must_use]
    pub fn button_at(&self, point: Point) -> Option<u32> {
        self.buttons
            .iter()
            .find(|(area, _)| area.holds(point))
            .map(|(_, button)| button.number)
    }

    #[must_use]
    pub fn area_of_the_button(&self, number: u32) -> Option<Area> {
        self.buttons
            .iter()
            .find(|(_, button)| button.number == number)
            .map(|(area, _)| *area)
    }

    #[must_use]
    pub fn shapes(&self, colors: &Colors) -> Vec<Shape> {
        let text = colors.text.opaque();
        let background = colors.background.opaque();
        let mut shapes = Vec::new();
        if self.block.covers_what_is_below {
            shapes.push(Shape::Fill {
                area: self.whole,
                radius: RADIUS,
                color: background,
            });
            shapes.push(Shape::Outline {
                area: self.whole,
                radius: RADIUS,
                color: text,
                thickness: THICKNESS_OF_THE_EDGE,
            });
        }
        for (area, line) in &self.lines {
            shapes.push(line_of_text(*area, text, line));
        }
        for (area, button) in &self.buttons {
            let color_of_the_title = if button.is_the_first_choice {
                shapes.push(Shape::Fill {
                    area: *area,
                    radius: RADIUS,
                    color: text,
                });
                background
            } else {
                shapes.push(Shape::Outline {
                    area: *area,
                    radius: RADIUS,
                    color: text,
                    thickness: THICKNESS_OF_THE_EDGE,
                });
                text
            };
            let place_of_the_title = Area {
                x: area.x + BLANK_IN_A_BUTTON,
                width: area.width - BLANK_IN_A_BUTTON,
                ..*area
            };
            shapes.push(line_of_text(
                place_of_the_title,
                color_of_the_title,
                button.title,
            ));
        }
        shapes
    }

    fn area_of_the_text(&self) -> Area {
        let mut lines = self.lines.iter().map(|(area, _)| *area);
        let first = lines.next().unwrap_or_default();
        let last = lines.next_back().unwrap_or(first);
        Area {
            height: last.y + last.height - first.y,
            ..first
        }
    }

    #[must_use]
    pub fn elements(&self) -> Vec<Element> {
        let text = Element {
            number: self.block.number_of_the_text,
            list: None,
            area: self.area_of_the_text(),
            label: self.block.text.clone(),
            has_a_menu: false,
            kind: ElementKind::Text,
        };
        let buttons = self.buttons.iter().map(|(area, button)| Element {
            number: button.number,
            list: None,
            area: *area,
            label: button.title.to_owned(),
            has_a_menu: false,
            kind: ElementKind::Button,
        });
        [text].into_iter().chain(buttons).collect()
    }
}
