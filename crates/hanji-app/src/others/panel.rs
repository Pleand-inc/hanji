use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::elements::{Element, ElementKind};
use hanji_configuration::pipe::picture::{Field, TextAlign, TextLook};
use hanji_configuration::pipe::shape::{Area, Color, Point};
use hanji_configuration::terminal::colors::Colors;

use crate::accessibility::ActOfAPress;
use crate::others::press::{Chosen, Press};
use crate::text_field::PartsOfTheField;

pub const FIRST_NUMBER_OF_THE_PANEL: u32 = 0x4000_0000;

const NUMBER_OF_THE_LIST: u32 = FIRST_NUMBER_OF_THE_PANEL;
const POINTS_OF_A_TITLE: f32 = 16.0;
const POINTS_OF_A_TEXT: f32 = 14.0;
const POINTS_OF_A_CODE: f32 = 28.0;
const WIDEST_PANEL: f32 = 560.0;
const BLANK_AROUND: f32 = 24.0;
const BLANK_BETWEEN: f32 = 4.0;
const BLANK_ABOVE_A_TITLE: f32 = 16.0;
const HEIGHT_OF_A_BUTTON: f32 = 32.0;
const BLANK_IN_A_BUTTON: f32 = 12.0;
const BLANK_BETWEEN_THE_BUTTONS: f32 = 8.0;
const INDENT_OF_A_ROW: f32 = 8.0;
const RADIUS: f32 = 6.0;
const THICKNESS_OF_THE_EDGE: f32 = 1.0;
const PART_OF_A_WIDE_LETTER: f32 = 0.95;
const PART_OF_A_NARROW_LETTER: f32 = 0.58;
const OPACITY_OF_THE_SELECTION: f32 = 0.15;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OfTheWindow {
    pub shown: Chosen,
    pub is_cut: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PanelButton {
    pub title: &'static str,
    pub press: Press,
    pub is_the_first_choice: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Row {
    pub text: String,
    pub notes: Vec<String>,
    pub press: Option<Press>,
    pub is_selected: bool,
    pub buttons: Vec<PanelButton>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Part {
    Title(String),
    Text(String),
    Code(String),
    Row(Row),
    Buttons(Vec<PanelButton>),
    Field(PartsOfTheField),
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Panel {
    pub parts: Vec<Part>,
}

impl PanelButton {
    #[must_use]
    pub const fn first(title: &'static str, press: Press) -> Self {
        Self {
            title,
            press,
            is_the_first_choice: true,
        }
    }

    #[must_use]
    pub const fn other(title: &'static str, press: Press) -> Self {
        Self {
            title,
            press,
            is_the_first_choice: false,
        }
    }
}

impl Row {
    #[must_use]
    pub const fn of(text: String) -> Self {
        Self {
            text,
            notes: Vec::new(),
            press: None,
            is_selected: false,
            buttons: Vec::new(),
        }
    }
}

impl Panel {
    pub fn title(&mut self, text: impl Into<String>) {
        self.parts.push(Part::Title(text.into()));
    }

    pub fn text(&mut self, text: impl Into<String>) {
        self.parts.push(Part::Text(text.into()));
    }

    pub fn row(&mut self, row: Row) {
        self.parts.push(Part::Row(row));
    }

    pub fn field(&mut self, parts: PartsOfTheField) {
        self.parts.push(Part::Field(parts));
    }

    pub fn buttons(&mut self, buttons: Vec<PanelButton>) {
        self.parts.push(Part::Buttons(buttons));
    }
}

fn width_of(text: &str, points: f32) -> f32 {
    text.chars()
        .map(|letter| {
            if letter.is_ascii() {
                PART_OF_A_NARROW_LETTER
            } else {
                PART_OF_A_WIDE_LETTER
            }
        })
        .sum::<f32>()
        * points
}

#[must_use]
pub fn lines_within(text: &str, width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split(' ') {
        let longer = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if line.is_empty() || width_of(&longer, POINTS_OF_A_TEXT) <= width {
            line = longer;
        } else {
            lines.push(std::mem::replace(&mut line, word.to_owned()));
        }
    }
    lines.push(line);
    lines
}

#[derive(Clone, PartialEq, Debug)]
struct PlacedPress {
    area: Area,
    number: u32,
    press: Press,
}

#[derive(Clone, PartialEq, Debug)]
pub struct PlacedPanel {
    whole: Area,
    inside: Area,
    shapes: Vec<Shape>,
    elements: Vec<Element>,
    presses: Vec<PlacedPress>,
    height_of_the_parts: f32,
}

struct Placing {
    text: Color,
    background: Color,
    selection: Color,
    line: f32,
    placed: PlacedPanel,
    y: f32,
}

impl Placing {
    fn row_of(&self, height: f32) -> Area {
        Area {
            y: self.y,
            height,
            ..self.placed.inside
        }
    }

    fn next_number(&self) -> u32 {
        let count = u32::try_from(self.placed.elements.len()).unwrap_or(0);
        NUMBER_OF_THE_LIST + 1 + count
    }

    fn read_aloud(&mut self, (area, label): (Area, String), kind: ElementKind) -> u32 {
        let number = self.next_number();
        let list = matches!(kind, ElementKind::EntryOfAList { .. }).then_some(NUMBER_OF_THE_LIST);
        self.placed.elements.push(Element {
            number,
            list,
            area,
            label,
            has_a_menu: false,
            kind,
        });
        number
    }

    fn letters(&mut self, (area, text): (Area, &str), (points, color): (f32, Color)) {
        self.placed.shapes.push(Shape::Text {
            area,
            look: TextLook {
                is_in_the_font_of_the_terminal: false,
                is_bold: points > POINTS_OF_A_TEXT,
                size: points,
            },
            align: TextAlign::Start,
            color,
            text: text.to_owned(),
        });
    }

    fn lines_of_text(&mut self, text: &str, indent: f32) {
        let height = self.line * POINTS_OF_A_TEXT;
        let width = self.placed.inside.width - indent;
        let color = self.text;
        for line in lines_within(text, width) {
            let row = self.row_of(height);
            let area = Area {
                x: row.x + indent,
                width,
                ..row
            };
            self.letters((area, &line), (POINTS_OF_A_TEXT, color));
            self.y += height + BLANK_BETWEEN;
        }
    }

    fn text(&mut self, text: &str) {
        let start = self.y;
        self.lines_of_text(text, 0.0);
        let whole = Area {
            y: start,
            height: self.y - start,
            ..self.placed.inside
        };
        self.read_aloud((whole, text.to_owned()), ElementKind::Text);
    }

    fn one_line(&mut self, text: &str, points: f32) {
        let area = self.row_of(self.line * points);
        let color = self.text;
        self.letters((area, text), (points, color));
        self.read_aloud((area, text.to_owned()), ElementKind::Text);
        self.y += area.height + BLANK_BETWEEN;
    }

    fn button(&mut self, button: &PanelButton, (x, y): (f32, f32)) -> f32 {
        let width = width_of(button.title, POINTS_OF_A_TEXT) + 2.0 * BLANK_IN_A_BUTTON;
        let area = Area {
            x,
            y,
            width,
            height: HEIGHT_OF_A_BUTTON,
        };
        let color = if button.is_the_first_choice {
            self.placed.shapes.push(Shape::Fill {
                area,
                radius: RADIUS,
                color: self.text,
            });
            self.background
        } else {
            self.placed.shapes.push(Shape::Outline {
                area,
                radius: RADIUS,
                color: self.text,
                thickness: THICKNESS_OF_THE_EDGE,
            });
            self.text
        };
        let title = Area {
            x: x + BLANK_IN_A_BUTTON,
            width: width - BLANK_IN_A_BUTTON,
            ..area
        };
        self.letters((title, button.title), (POINTS_OF_A_TEXT, color));
        let number = self.read_aloud((area, button.title.to_owned()), ElementKind::Button);
        self.placed.presses.push(PlacedPress {
            area,
            number,
            press: button.press,
        });
        width
    }

    fn buttons(&mut self, buttons: &[PanelButton]) {
        let start = self.placed.inside.x;
        let end = start + self.placed.inside.width;
        let mut x = start;
        self.y += BLANK_BETWEEN;
        for button in buttons {
            let width = width_of(button.title, POINTS_OF_A_TEXT) + 2.0 * BLANK_IN_A_BUTTON;
            if x > start && x + width > end {
                x = start;
                self.y += HEIGHT_OF_A_BUTTON + BLANK_BETWEEN_THE_BUTTONS;
            }
            x += self.button(button, (x, self.y)) + BLANK_BETWEEN_THE_BUTTONS;
        }
        self.y += HEIGHT_OF_A_BUTTON + BLANK_BETWEEN;
    }

    fn row(&mut self, row: &Row) {
        let area = self.row_of(HEIGHT_OF_A_BUTTON);
        if row.is_selected {
            self.placed.shapes.push(Shape::Fill {
                area,
                radius: RADIUS,
                color: self.selection,
            });
        }
        let text = Area {
            x: area.x + INDENT_OF_A_ROW,
            width: area.width - INDENT_OF_A_ROW,
            ..area
        };
        let color = self.text;
        self.letters((text, &row.text), (POINTS_OF_A_TEXT, color));
        let kind = ElementKind::EntryOfAList {
            is_selected: row.is_selected,
        };
        let label = [vec![row.text.clone()], row.notes.clone()].concat();
        let number = self.read_aloud((area, label.join(". ")), kind);
        let mut right = area.x + area.width;
        for button in row.buttons.iter().rev() {
            let width = width_of(button.title, POINTS_OF_A_TEXT) + 2.0 * BLANK_IN_A_BUTTON;
            right -= width;
            self.button(button, (right, area.y));
            right -= BLANK_BETWEEN_THE_BUTTONS;
        }
        self.placed
            .presses
            .extend(row.press.map(|press| PlacedPress {
                area,
                number,
                press,
            }));
        self.y += HEIGHT_OF_A_BUTTON + BLANK_BETWEEN;
        for note in &row.notes {
            self.lines_of_text(note, INDENT_OF_A_ROW);
        }
    }

    fn field(&mut self, parts: &PartsOfTheField) {
        let area = self.row_of(HEIGHT_OF_A_BUTTON);
        self.placed.shapes.push(Shape::Outline {
            area,
            radius: RADIUS,
            color: self.text,
            thickness: THICKNESS_OF_THE_EDGE,
        });
        self.placed.shapes.push(Shape::Field(Field {
            area: Area {
                x: area.x + BLANK_IN_A_BUTTON,
                width: area.width - 2.0 * BLANK_IN_A_BUTTON,
                ..area
            },
            look: TextLook {
                is_in_the_font_of_the_terminal: false,
                is_bold: false,
                size: POINTS_OF_A_TEXT,
            },
            color: self.text,
            color_of_the_cursor: self.text,
            color_of_the_selection: self.selection,
            before: parts.before.clone(),
            selected: parts.selected.clone(),
            composition: parts.composition.clone(),
            after: parts.after.clone(),
        }));
        let text = [
            parts.before.as_str(),
            &parts.selected,
            &parts.composition,
            &parts.after,
        ]
        .concat();
        self.read_aloud((area, text), ElementKind::Text);
        self.y += HEIGHT_OF_A_BUTTON + BLANK_BETWEEN;
    }

    fn part(&mut self, part: &Part) {
        match part {
            Part::Title(text) => {
                self.y += BLANK_ABOVE_A_TITLE;
                self.one_line(text, POINTS_OF_A_TITLE);
            }
            Part::Text(text) => self.text(text),
            Part::Code(digits) => self.one_line(digits, POINTS_OF_A_CODE),
            Part::Row(row) => self.row(row),
            Part::Buttons(buttons) => self.buttons(buttons),
            Part::Field(parts) => self.field(parts),
        }
    }
}

impl Panel {
    #[must_use]
    pub fn within(
        &self,
        (window, scrolled): (Area, f32),
        (line, colors): (f32, &Colors),
    ) -> PlacedPanel {
        let width =
            (window.width - 2.0 * BLANK_AROUND).clamp(0.0, WIDEST_PANEL + 2.0 * BLANK_AROUND);
        let whole = Area {
            x: window.x + (window.width - width) / 2.0,
            y: window.y + BLANK_AROUND,
            width,
            height: (window.height - 2.0 * BLANK_AROUND).max(0.0),
        };
        let inside = Area {
            x: whole.x + BLANK_AROUND,
            width: (whole.width - 2.0 * BLANK_AROUND).max(0.0),
            ..whole
        };
        let mut placing = Placing {
            text: colors.text.opaque(),
            background: colors.background.opaque(),
            selection: colors.text.with_an_opacity_of(OPACITY_OF_THE_SELECTION),
            line,
            y: whole.y - scrolled,
            placed: PlacedPanel {
                whole,
                inside,
                shapes: Vec::new(),
                elements: Vec::new(),
                presses: Vec::new(),
                height_of_the_parts: 0.0,
            },
        };
        for part in &self.parts {
            placing.part(part);
        }
        let end = placing.y + scrolled + BLANK_AROUND;
        let mut placed = placing.placed;
        placed.height_of_the_parts = end - whole.y;
        placed.whole.height = whole.height.min(placed.height_of_the_parts);
        placed
    }
}

impl PlacedPanel {
    #[must_use]
    pub fn furthest_scroll(&self) -> f32 {
        (self.height_of_the_parts - self.whole.height).max(0.0)
    }

    #[must_use]
    pub fn holds(&self, point: Point) -> bool {
        self.whole.holds(point)
    }

    #[must_use]
    pub fn number_at(&self, point: Point) -> Option<u32> {
        self.presses
            .iter()
            .find(|placed| self.whole.holds(point) && placed.area.holds(point))
            .map(|placed| placed.number)
    }

    #[must_use]
    pub fn press_of(&self, number: u32) -> Option<Press> {
        self.presses
            .iter()
            .find(|placed| placed.number == number)
            .map(|placed| placed.press)
    }

    #[must_use]
    pub fn offers(&self, press: Press) -> bool {
        self.presses.iter().any(|placed| placed.press == press)
    }

    pub fn acts(&self) -> impl Iterator<Item = (u32, ActOfAPress)> {
        let presses = self.presses.iter();
        presses.map(|placed| (placed.number, ActOfAPress::InThePanel(placed.press)))
    }

    #[must_use]
    pub fn shapes(&self, colors: &Colors) -> Vec<Shape> {
        vec![
            Shape::Fill {
                area: self.whole,
                radius: RADIUS,
                color: colors.background.opaque(),
            },
            Shape::Outline {
                area: self.whole,
                radius: RADIUS,
                color: colors.text.opaque(),
                thickness: THICKNESS_OF_THE_EDGE,
            },
            Shape::Group {
                area: self.whole,
                shapes: self.shapes.clone(),
            },
        ]
    }

    #[must_use]
    pub fn elements(&self) -> Vec<Element> {
        let list = Element {
            number: NUMBER_OF_THE_LIST,
            list: None,
            area: self.whole,
            label: String::new(),
            has_a_menu: false,
            kind: ElementKind::List,
        };
        let is_seen = |element: &&Element| {
            element.area.y + element.area.height > self.whole.y
                && element.area.y < self.whole.y + self.whole.height
        };
        let seen = self.elements.iter().filter(is_seen).cloned();
        [list].into_iter().chain(seen).collect()
    }
}
