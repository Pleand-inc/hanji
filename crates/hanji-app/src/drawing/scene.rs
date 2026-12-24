use crate::accessibility::ActsOfPresses;
use crate::drawing::colors::Colors;
use crate::drawing::grid::Grid;
use crate::drawing::screen::CursorShape;
use crate::drawing::terminal::ShownTerminal;
use crate::motion::Step;
use crate::pipe::elements::Element;
use crate::pipe::picture::{Field, Item, Picture, TextLook};
use crate::pipe::shape::{Area, Color, Size};

const BLANK_BESIDE_THE_NOTICE: f32 = 8.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CursorOptions {
    pub shape: CursorShape,
    pub blinks: bool,
}

impl Default for CursorOptions {
    fn default() -> Self {
        Self {
            shape: CursorShape::Block,
            blinks: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Situation {
    pub size: Size,
    pub grid: Grid,
    pub font_size: f32,
    pub colors: Colors,
    pub opacity: f32,
    pub cursor: CursorOptions,
    pub is_active: bool,
    pub a_question_or_field_takes_the_keys: bool,
    pub step: Step,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Shape {
    Fill {
        area: Area,
        radius: f32,
        color: Color,
    },
    Outline {
        area: Area,
        radius: f32,
        color: Color,
        thickness: f32,
    },
    Text {
        area: Area,
        look: TextLook,
        color: Color,
        text: String,
    },
    Field(Field),
    TurningSign {
        area: Area,
        color: Color,
    },
    Group {
        area: Area,
        shapes: Vec<Shape>,
    },
}

impl Shape {
    fn is_moving(&self) -> bool {
        match self {
            Self::TurningSign { .. } => true,
            Self::Group { shapes, .. } => shapes.iter().any(Self::is_moving),
            Self::Fill { .. } | Self::Outline { .. } | Self::Text { .. } | Self::Field(_) => false,
        }
    }

    fn items(&self, step: Step) -> Vec<Item> {
        match self {
            Self::Fill {
                area,
                radius,
                color,
            } => vec![Item::Fill {
                area: *area,
                radius: *radius,
                color: *color,
            }],
            Self::Outline {
                area,
                radius,
                color,
                thickness,
            } => vec![Item::Outline {
                area: *area,
                radius: *radius,
                color: *color,
                thickness: *thickness,
            }],
            Self::Text {
                area,
                look,
                color,
                text,
            } => vec![Item::Label {
                area: *area,
                look: *look,
                color: *color,
                text: text.clone(),
            }],
            Self::Field(field) => vec![Item::Field(field.clone())],
            Self::TurningSign { area, color } => vec![Item::TurningSign {
                area: *area,
                step: step.of_the_signs,
                color: *color,
            }],
            Self::Group { area, shapes } => {
                let mut items = vec![Item::Clip(*area)];
                items.extend(shapes.iter().flat_map(|shape| shape.items(step)));
                items.push(Item::EndOfTheClip);
                items
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Movement {
    pub has_a_turning_sign: bool,
    pub has_a_blinking_cursor: bool,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Scene {
    pub panels: Vec<Shape>,
    pub elements_of_the_panels: Vec<Element>,
    pub acts_of_the_elements: ActsOfPresses,
    pub terminals: Vec<ShownTerminal>,
    pub above_the_terminals: Vec<Shape>,
}

impl Scene {
    #[must_use]
    pub fn movement(&self, situation: &Situation) -> Movement {
        Movement {
            has_a_turning_sign: self.panels.iter().any(Shape::is_moving),
            has_a_blinking_cursor: self
                .terminals
                .iter()
                .any(|terminal| terminal.has_a_blinking_cursor(situation)),
        }
    }

    #[must_use]
    pub fn picture(&self, situation: &Situation, notice: Option<&str>) -> Picture {
        let panels = self
            .panels
            .iter()
            .flat_map(|shape| shape.items(situation.step));
        let terminals = self
            .terminals
            .iter()
            .flat_map(|terminal| terminal.items(situation));
        let above = self
            .above_the_terminals
            .iter()
            .flat_map(|shape| shape.items(situation.step));
        let notice = notice
            .into_iter()
            .flat_map(|text| notice_items(text, situation));
        Picture {
            size: situation.size,
            base: situation
                .colors
                .background
                .with_an_opacity_of(situation.opacity),
            items: panels.chain(terminals).chain(above).chain(notice).collect(),
        }
    }
}

#[must_use]
pub fn place_of_the_notice(size: Size, grid: &Grid) -> Area {
    Area {
        x: 0.0,
        y: size.height - grid.cell.height,
        width: size.width,
        height: grid.cell.height,
    }
}

fn notice_items(text: &str, situation: &Situation) -> [Item; 2] {
    let area = place_of_the_notice(situation.size, &situation.grid);
    let colors = situation.colors;
    [
        Item::Fill {
            area,
            radius: 0.0,
            color: colors.text.opaque(),
        },
        Item::Label {
            area: Area {
                x: area.x + BLANK_BESIDE_THE_NOTICE,
                width: area.width - 2.0 * BLANK_BESIDE_THE_NOTICE,
                ..area
            },
            look: TextLook {
                is_in_the_font_of_the_terminal: true,
                is_bold: false,
                size: situation.font_size,
            },
            color: colors.background.opaque(),
            text: text.to_owned(),
        },
    ]
}
