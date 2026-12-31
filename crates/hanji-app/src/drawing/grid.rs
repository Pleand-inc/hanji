use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::shape::{Area, Point, Size};
use hanji_configuration::pipe::told::Metrics;
use hanji_configuration::whole_numbers::whole_part_of;

use crate::drawing::screen::Dimensions;

const MOST_COLUMNS: u16 = 1_000;
const FEWEST_COLUMNS_BESIDE_A_MARGIN: u16 = 20;
const MOST_ROWS: u16 = 500;
const PART_OF_A_CELL_LOST_BY_ROUNDING: f32 = 0.001;
const PART_OF_A_PIXEL_LOST_BY_ROUNDING: f32 = 0.01;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Room {
    pub dimensions: Dimensions,
    pub width_of_a_cell_in_pixels: u16,
    pub height_of_a_cell_in_pixels: u16,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Grid {
    pub cell: Size,
    width_in_pixels: u16,
    height_in_pixels: u16,
    scale: f32,
    margin: f32,
}

impl Grid {
    #[must_use]
    pub fn at_the_scale(scale: f32, metrics: &Metrics) -> Option<Self> {
        let grid = Self {
            cell: metrics.cell,
            width_in_pixels: metrics.width_in_pixels,
            height_in_pixels: metrics.height_in_pixels,
            scale,
            margin: 0.0,
        };
        let fits = |points: f32, pixels: u16| {
            pixels > 0
                && (points * scale - f32::from(pixels)).abs() < PART_OF_A_PIXEL_LOST_BY_ROUNDING
        };
        (fits(metrics.cell.width, metrics.width_in_pixels)
            && fits(metrics.cell.height, metrics.height_in_pixels))
        .then_some(grid)
    }

    #[must_use]
    pub fn with_a_margin_of(self, margin: f32) -> Self {
        Self { margin, ..self }
    }

    fn columns_in(&self, width: f32) -> u16 {
        whole_part_of(width / self.cell.width + PART_OF_A_CELL_LOST_BY_ROUNDING).min(MOST_COLUMNS)
    }

    #[must_use]
    pub fn area_of_the_cells_in(&self, area: Area) -> Area {
        let width = area.width - 2.0 * self.margin;
        if self.columns_in(width) < FEWEST_COLUMNS_BESIDE_A_MARGIN {
            return area;
        }
        Area {
            x: area.x + self.margin,
            width,
            ..area
        }
    }

    #[must_use]
    pub fn corner_of_the_cells_in(&self, area: Area) -> Point {
        let Area { x, y, .. } = self.area_of_the_cells_in(area);
        self.on_a_whole_pixel(Point { x, y })
    }

    #[must_use]
    pub fn room_in(&self, area: Area) -> Room {
        let rows = area.height / self.cell.height + PART_OF_A_CELL_LOST_BY_ROUNDING;
        Room {
            dimensions: Dimensions {
                columns: self.columns_in(self.area_of_the_cells_in(area).width),
                rows: whole_part_of(rows).min(MOST_ROWS),
            },
            width_of_a_cell_in_pixels: self.width_in_pixels,
            height_of_a_cell_in_pixels: self.height_in_pixels,
        }
    }

    fn on_a_whole_pixel(&self, point: Point) -> Point {
        Point {
            x: (point.x * self.scale).round() / self.scale,
            y: (point.y * self.scale).round() / self.scale,
        }
    }

    #[must_use]
    pub fn point_of(&self, origin: Point, place: CellPlace) -> Point {
        Point {
            x: origin.x + f32::from(place.column) * self.cell.width,
            y: origin.y + f32::from(place.row) * self.cell.height,
        }
    }

    #[must_use]
    pub fn area_of(&self, point: Point, cells: u16) -> Area {
        Area {
            x: point.x,
            y: point.y,
            width: f32::from(cells) * self.cell.width,
            height: self.cell.height,
        }
    }
}
