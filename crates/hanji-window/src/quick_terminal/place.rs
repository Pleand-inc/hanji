use std::num::TryFromIntError;

use hanji_configuration::quick_terminal::{Edge, PlaceAtAnEdge};
use hanji_configuration::whole_numbers::whole_part_of;

use crate::bounds::Bounds;
use crate::cell::Cell;

const LEAST_COLUMNS: i32 = 20;
const LEAST_ROWS: i32 = 5;

pub fn bounds_of(
    place: PlaceAtAnEdge,
    (room, cell): (Bounds, Cell),
) -> Result<Bounds, TryFromIntError> {
    let length = |free: i32, least: i32| length_in(place.percent, (free, least));
    let height = || length(room.height(), LEAST_ROWS * i32::from(cell.height));
    let width = || length(room.width(), LEAST_COLUMNS * i32::from(cell.width));
    Ok(match place.edge {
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

fn length_in(percent: f32, (free, least): (i32, i32)) -> Result<i32, TryFromIntError> {
    let share = f32::from(u16::try_from(free)?) * percent / 100.0;
    Ok(i32::from(whole_part_of(share)).max(least).min(free))
}
