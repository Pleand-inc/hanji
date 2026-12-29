use std::num::TryFromIntError;

use hanji_configuration::whole_numbers::whole_part_of;

use crate::bounds::Bounds;
use crate::cell::Cell;

const LEAST_COLUMNS: i32 = 20;
const LEAST_ROWS: i32 = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PlaceAtAnEdge {
    pub edge: Edge,
    pub percent: f32,
}

impl PlaceAtAnEdge {
    pub fn bounds_in(self, room: Bounds, cell: Cell) -> Result<Bounds, TryFromIntError> {
        let height = || self.length_of(room.height(), LEAST_ROWS * i32::from(cell.height));
        let width = || self.length_of(room.width(), LEAST_COLUMNS * i32::from(cell.width));
        Ok(match self.edge {
            Edge::Top => Bounds {
                bottom: room.top + height()?,
                ..room
            },
            Edge::Bottom => Bounds {
                top: room.bottom - height()?,
                ..room
            },
            Edge::Left => Bounds {
                right: room.left + width()?,
                ..room
            },
            Edge::Right => Bounds {
                left: room.right - width()?,
                ..room
            },
        })
    }

    fn length_of(self, free: i32, least: i32) -> Result<i32, TryFromIntError> {
        let share = f32::from(u16::try_from(free)?) * self.percent / 100.0;
        Ok(i32::from(whole_part_of(share)).max(least).min(free))
    }
}
