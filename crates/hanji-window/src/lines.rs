pub mod field;
pub mod turning;

use std::f32::consts::TAU;

use hanji_configuration::pipe::picture::LineKind;
use hanji_configuration::pipe::shape::{Area, Point};
use hanji_configuration::whole_numbers::nearest_whole;

use crate::cell::Cell;

pub const POINTS_OF_A_THIN_CURSOR: f32 = 2.0;
const LINES_IN_THE_HEIGHT_OF_A_CELL: f32 = 16.0;
const PART_OF_THE_BASELINE_ABOVE_WHICH_A_LINE_STRIKES: f32 = 0.3;
const POINTS_OF_A_WAVE: u16 = 8;
const LINES_IN_A_DASH: u16 = 3;
const LINES_IN_A_DOUBLE_LINE: u16 = 3;

#[must_use]
pub fn middle_of_the_edge(area: Area, thickness: f32) -> Option<Area> {
    let has_room = thickness <= area.width && thickness <= area.height;
    has_room.then(|| Area {
        x: area.x + thickness / 2.0,
        y: area.y + thickness / 2.0,
        width: area.width - thickness,
        height: area.height - thickness,
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CellLines {
    cell: Cell,
    pub thickness: u16,
}

impl CellLines {
    #[must_use]
    pub fn of(cell: Cell) -> Self {
        let thickness = f32::from(cell.height) / LINES_IN_THE_HEIGHT_OF_A_CELL;
        Self {
            cell,
            thickness: nearest_whole(thickness).max(1),
        }
    }

    #[must_use]
    pub fn areas(self, kind: LineKind, cells: u16) -> Vec<Area> {
        let width = cells.saturating_mul(self.cell.width);
        let whole = |top| self.piece((0, width), top);
        match kind {
            LineKind::Straight => vec![whole(self.top_of_a_line(self.thickness))],
            LineKind::Double => {
                let top = self.top_of_a_line(LINES_IN_A_DOUBLE_LINE * self.thickness);
                vec![whole(top), whole(top + 2 * self.thickness)]
            }
            LineKind::Dotted => self.pieces(self.thickness, width),
            LineKind::Dashed => self.pieces(LINES_IN_A_DASH * self.thickness, width),
            LineKind::ThroughTheLetters => {
                let baseline = f32::from(self.cell.baseline);
                let above =
                    nearest_whole(baseline * PART_OF_THE_BASELINE_ABOVE_WHICH_A_LINE_STRIKES);
                vec![whole(self.cell.baseline - above)]
            }
            LineKind::AboveTheLetters => vec![whole(0)],
            LineKind::Curly => Vec::new(),
        }
    }

    #[must_use]
    pub fn wave(self, cells: u16) -> Vec<Point> {
        let height = LINES_IN_A_DOUBLE_LINE * self.thickness;
        let middle = f32::from(self.top_of_a_line(height)) + f32::from(height) / 2.0;
        (0..=cells.saturating_mul(POINTS_OF_A_WAVE))
            .map(|step| {
                let waves = f32::from(step) / f32::from(POINTS_OF_A_WAVE);
                Point {
                    x: waves * f32::from(self.cell.width),
                    y: middle + f32::from(self.thickness) * (TAU * waves).sin(),
                }
            })
            .collect()
    }

    fn top_of_a_line(self, height: u16) -> u16 {
        let below_the_letters = self.cell.baseline + self.thickness + 1;
        below_the_letters.min(self.cell.height.saturating_sub(height))
    }

    fn piece(self, (start, end): (u16, u16), top: u16) -> Area {
        Area {
            x: f32::from(start),
            y: f32::from(top),
            width: f32::from(end - start),
            height: f32::from(self.thickness),
        }
    }

    fn pieces(self, length: u16, width: u16) -> Vec<Area> {
        let top = self.top_of_a_line(self.thickness);
        (0..width)
            .step_by(usize::from(length + self.thickness))
            .map(|start| self.piece((start, width.min(start.saturating_add(length))), top))
            .collect()
    }
}
