use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::picture::TextLook;
use hanji_configuration::pipe::shape::{Area, Point};

use crate::drawing::scene::Situation;
use crate::own_look::line_of_text;

const BLANK_BESIDE_THE_ADDRESS: f32 = 8.0;

#[derive(Clone, PartialEq, Debug)]
pub struct PointedAddress {
    pub address: String,
    pub pointer: Point,
}

impl PointedAddress {
    #[must_use]
    pub fn area_in(&self, place: Area, situation: &Situation) -> Area {
        let cell = situation.grid.cell;
        let width_of_the_cells: f32 = self
            .address
            .chars()
            .map(|letter| {
                if letter.is_ascii() {
                    cell.width
                } else {
                    2.0 * cell.width
                }
            })
            .sum();
        let at_the_lower_edge = Area {
            x: place.x,
            y: place.y + place.height - cell.height,
            width: 2.0f32
                .mul_add(BLANK_BESIDE_THE_ADDRESS, width_of_the_cells)
                .min(place.width),
            height: cell.height,
        };
        let end_of_the_row_of_the_pointer = self.pointer.y + cell.height;
        if end_of_the_row_of_the_pointer <= at_the_lower_edge.y {
            at_the_lower_edge
        } else {
            Area {
                y: place.y,
                ..at_the_lower_edge
            }
        }
    }

    #[must_use]
    pub fn shapes_in(&self, place: Area, situation: &Situation) -> [Shape; 2] {
        let area = self.area_in(place, situation);
        let look = TextLook {
            is_in_the_font_of_the_terminal: true,
            is_bold: false,
            size: situation.font_size,
        };
        let of_the_words = Area {
            x: area.x + BLANK_BESIDE_THE_ADDRESS,
            width: 2.0f32.mul_add(-BLANK_BESIDE_THE_ADDRESS, area.width),
            ..area
        };
        [
            Shape::Fill {
                area,
                radius: 0.0,
                color: situation.colors.text.opaque(),
            },
            line_of_text(
                (of_the_words, &self.address),
                (look, situation.colors.background.opaque()),
            ),
        ]
    }
}
