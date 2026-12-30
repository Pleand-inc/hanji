use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::elements::{Element, ElementKind};
use hanji_configuration::pipe::shape::{Area, Point};
use hanji_configuration::terminal::colors::Colors;

use crate::own_look::{
    BLANK_BETWEEN_THE_BUTTONS, Emphasis, HEIGHT_OF_A_BUTTON, OwnLook, POINTS_OF_A_TEXT,
    line_of_text, plain_text,
};

const ENDS_OF_A_SENTENCE: [&str; 2] = [". ", "? "];
const WIDEST_TEXT: f32 = 560.0;
const BLANK_AROUND_THE_TEXT: f32 = 24.0;
const BLANK_BETWEEN_THE_LINES: f32 = 4.0;
const BLANK_ABOVE_THE_BUTTONS: f32 = 16.0;
const WIDTH_OF_A_BUTTON: f32 = 88.0;
const BLANK_UNDER_A_BLOCK_AT_THE_END: f32 = 8.0;
const BLANK_OVER_AND_UNDER_THE_TEXT_AT_THE_END: f32 = 12.0;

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

fn height_of_the_texts(texts: &[String], line: f32) -> f32 {
    let steps = texts.iter().map(|_| line + BLANK_BETWEEN_THE_LINES);
    steps.sum::<f32>() - BLANK_BETWEEN_THE_LINES
}

impl Block {
    fn height_in_lines_of(&self, line: f32) -> f32 {
        let height_of_the_buttons = if self.buttons.is_empty() {
            0.0
        } else {
            BLANK_ABOVE_THE_BUTTONS + HEIGHT_OF_A_BUTTON
        };
        height_of_the_texts(&lines_of(&self.text), line) + height_of_the_buttons
    }

    #[must_use]
    pub fn at_the_end_of(self, area: Area, height_of_a_line_of_one_point: f32) -> PlacedBlock {
        let line = height_of_a_line_of_one_point * POINTS_OF_A_TEXT;
        let height_of_the_text = self.height_in_lines_of(line);
        let room_for_the_blanks = area.height - BLANK_UNDER_A_BLOCK_AT_THE_END - height_of_the_text;
        let blank =
            (room_for_the_blanks / 2.0).clamp(0.0, BLANK_OVER_AND_UNDER_THE_TEXT_AT_THE_END);
        let height = height_of_the_text + 2.0 * blank;
        let place = Area {
            y: area.y + area.height - BLANK_UNDER_A_BLOCK_AT_THE_END - height,
            height,
            ..area
        };
        self.centred_in(place, (line, blank))
    }

    #[must_use]
    pub fn within(self, area: Area, height_of_a_line_of_one_point: f32) -> PlacedBlock {
        let line = height_of_a_line_of_one_point * POINTS_OF_A_TEXT;
        self.centred_in(area, (line, BLANK_AROUND_THE_TEXT))
    }

    fn centred_in(
        self,
        area: Area,
        (line, blank_over_and_under_the_text): (f32, f32),
    ) -> PlacedBlock {
        let texts = lines_of(&self.text);
        let step = line + BLANK_BETWEEN_THE_LINES;
        let below_the_texts = height_of_the_texts(&texts, line) + BLANK_ABOVE_THE_BUTTONS;
        let height = self.height_in_lines_of(line);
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
            y: first.y + below_the_texts,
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
                y: first.y - blank_over_and_under_the_text,
                width: width + 2.0 * BLANK_AROUND_THE_TEXT,
                height: height + 2.0 * blank_over_and_under_the_text,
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
        let look = OwnLook::of(colors);
        let mut shapes = Vec::new();
        if self.block.covers_what_is_below {
            shapes.extend(look.sheet(self.whole));
        }
        for (area, line) in &self.lines {
            shapes.push(line_of_text(
                (*area, line),
                (plain_text(POINTS_OF_A_TEXT), look.text),
            ));
        }
        for (area, button) in &self.buttons {
            let emphasis = if button.is_the_first_choice {
                Emphasis::FirstChoice
            } else {
                Emphasis::OtherChoice
            };
            shapes.extend(look.button((*area, button.title), emphasis));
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
