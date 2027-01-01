use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::picture::TextAlign;
use hanji_configuration::pipe::shape::Area;
use hanji_configuration::terminal::colors::Colors;

use crate::own_look::{OwnLook, POINTS_OF_A_TEXT, RADIUS_OF_A_SURFACE, Touch, plain_text};
use crate::words::{lines_within, width_of};

const WIDEST_WORDS: f32 = 480.0;
const BLANK_OUTSIDE: f32 = 8.0;
const BLANK_BESIDE_THE_WORDS: f32 = 14.0;
const LEAST_BLANK_BESIDE_THE_WORDS: f32 = 8.0;
const BLANK_OVER_AND_UNDER_THE_WORDS: f32 = 8.0;
const BLANK_BETWEEN_THE_LINES: f32 = 2.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Top,
    LowerEdge,
}

#[derive(Clone, PartialEq, Debug)]
pub struct PlacedNotice {
    pub area: Area,
    lines: Vec<(Area, String)>,
}

impl PlacedNotice {
    #[must_use]
    pub fn of(text: &str, (place, height_of_a_line_of_one_point): (Area, f32), side: Side) -> Self {
        let around = 2.0 * (BLANK_OUTSIDE + BLANK_BESIDE_THE_WORDS);
        let room = (place.width - around).clamp(0.0, WIDEST_WORDS);
        let lines = lines_within(text, (room, POINTS_OF_A_TEXT));
        let widest = lines
            .iter()
            .map(|line| width_of(line, POINTS_OF_A_TEXT))
            .fold(0.0, f32::max);
        let width_of_the_words = widest.min(room).ceil();
        let width = 2.0f32.mul_add(BLANK_BESIDE_THE_WORDS, width_of_the_words);
        let line = height_of_a_line_of_one_point * POINTS_OF_A_TEXT;
        let step = line + BLANK_BETWEEN_THE_LINES;
        let height_of_the_words = lines.iter().map(|_| step).sum::<f32>() - BLANK_BETWEEN_THE_LINES;
        let height = 2.0f32.mul_add(BLANK_OVER_AND_UNDER_THE_WORDS, height_of_the_words);
        let area = Area {
            x: (place.x + (place.width - width) / 2.0).round(),
            y: match side {
                Side::Top => place.y + BLANK_OUTSIDE,
                Side::LowerEdge => (place.y + place.height - BLANK_OUTSIDE - height).max(place.y),
            },
            width,
            height,
        };
        let mut y = area.y + BLANK_OVER_AND_UNDER_THE_WORDS;
        let mut placed = Vec::new();
        for words in lines {
            let of_the_line = Area {
                x: area.x + LEAST_BLANK_BESIDE_THE_WORDS,
                y,
                width: 2.0f32.mul_add(-LEAST_BLANK_BESIDE_THE_WORDS, area.width),
                height: line,
            };
            placed.push((of_the_line, words));
            y += step;
        }
        Self {
            area,
            lines: placed,
        }
    }

    #[must_use]
    pub fn shapes(&self, colors: &Colors, touch: Touch) -> Vec<Shape> {
        let look = OwnLook::of(colors);
        let ground = Shape::Fill {
            area: self.area,
            radius: RADIUS_OF_A_SURFACE,
            color: look.ground_of_a_first_choice(touch),
        };
        let words = self.lines.iter().map(|(area, line)| Shape::Text {
            area: *area,
            look: plain_text(POINTS_OF_A_TEXT),
            align: TextAlign::Center,
            color: look.background,
            text: line.clone(),
        });
        [ground].into_iter().chain(words).collect()
    }
}
