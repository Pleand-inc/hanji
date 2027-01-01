use crate::pipe::picture::{Field, Item, TextAlign, TextLook};
use crate::pipe::shape::{Area, Color};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PlaceOfASample {
    pub area: Area,
    pub radius: f32,
    pub padding: f32,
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
        align: TextAlign,
        color: Color,
        text: String,
    },
    Field(Field),
    TurningSign {
        area: Area,
        color: Color,
    },
    TerminalSample(PlaceOfASample),
    Group {
        area: Area,
        shapes: Vec<Shape>,
    },
}

impl Shape {
    #[must_use]
    pub fn is_moving(&self) -> bool {
        match self {
            Self::TurningSign { .. } => true,
            Self::Group { shapes, .. } => shapes.iter().any(Self::is_moving),
            Self::Fill { .. }
            | Self::Outline { .. }
            | Self::Text { .. }
            | Self::Field(_)
            | Self::TerminalSample(_) => false,
        }
    }

    #[must_use]
    pub fn holds_a_sample(&self) -> bool {
        match self {
            Self::TerminalSample(_) => true,
            Self::Group { shapes, .. } => shapes.iter().any(Self::holds_a_sample),
            Self::Fill { .. }
            | Self::Outline { .. }
            | Self::Text { .. }
            | Self::Field(_)
            | Self::TurningSign { .. } => false,
        }
    }

    #[must_use]
    pub fn items(
        &self,
        step_of_the_signs: u8,
        items_of_the_sample: &dyn Fn(PlaceOfASample) -> Vec<Item>,
    ) -> Vec<Item> {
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
                align,
                color,
                text,
            } => vec![Item::Label {
                area: *area,
                look: *look,
                align: *align,
                color: *color,
                text: text.clone(),
            }],
            Self::Field(field) => vec![Item::Field(field.clone())],
            Self::TurningSign { area, color } => vec![Item::TurningSign {
                area: *area,
                step: step_of_the_signs,
                color: *color,
            }],
            Self::TerminalSample(place) => items_of_the_sample(*place),
            Self::Group { area, shapes } => {
                let mut items = vec![Item::Clip(*area)];
                items.extend(
                    shapes
                        .iter()
                        .flat_map(|shape| shape.items(step_of_the_signs, items_of_the_sample)),
                );
                items.push(Item::EndOfTheClip);
                items
            }
        }
    }
}
