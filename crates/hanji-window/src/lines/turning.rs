use std::f32::consts::TAU;

use hanji_configuration::pipe::shape::{Area, Point};

const STEPS_OF_A_TURN: u8 = 8;
const PART_OF_A_TURN_IN_THE_ARC: f32 = 0.75;
const PART_OF_THE_SIGN_THAT_ITS_LINE_TAKES: f32 = 0.125;
const PIECES_OF_THE_ARC: u8 = 36;
const PIECES_IN_A_STROKE: usize = 2;

#[derive(Clone, PartialEq, Debug)]
pub struct TurningArc {
    pub thickness: f32,
    pub overlapping_strokes: Vec<(Point, Point)>,
}

impl TurningArc {
    #[must_use]
    pub fn of(area: Area, step: u8) -> Self {
        let size = area.width.min(area.height);
        let thickness = (size * PART_OF_THE_SIGN_THAT_ITS_LINE_TAKES).max(1.0);
        let radius = ((size - thickness) / 2.0).max(0.0);
        let start = f32::from(step % STEPS_OF_A_TURN) / f32::from(STEPS_OF_A_TURN);
        let points: Vec<Point> = (0..=PIECES_OF_THE_ARC)
            .map(|piece| {
                let part_of_the_arc = f32::from(piece) / f32::from(PIECES_OF_THE_ARC);
                let turned = start + PART_OF_A_TURN_IN_THE_ARC * part_of_the_arc;
                let (right, up) = (TAU * turned).sin_cos();
                Point {
                    x: area.x + area.width / 2.0 + radius * right,
                    y: area.y + area.height / 2.0 - radius * up,
                }
            })
            .collect();
        let ends = points.iter().skip(PIECES_IN_A_STROKE);
        Self {
            thickness,
            overlapping_strokes: points.iter().copied().zip(ends.copied()).collect(),
        }
    }
}
