use std::num::NonZeroU16;

use hanji_configuration::pipe::shape::{Area, Point};

const DOTS_OF_AN_INCH_AT_100_PERCENT: f32 = 96.0;

#[must_use]
pub fn scale_of(dots_of_an_inch: NonZeroU16) -> f32 {
    f32::from(dots_of_an_inch.get()) / DOTS_OF_AN_INCH_AT_100_PERCENT
}

#[must_use]
pub fn point_on_a_whole_pixel(point: Point, scale: f32) -> Point {
    Point {
        x: (point.x * scale).round(),
        y: (point.y * scale).round(),
    }
}

#[must_use]
pub fn area_on_whole_pixels(area: Area, scale: f32) -> Area {
    let far_corner = Point {
        x: area.x + area.width,
        y: area.y + area.height,
    };
    let Point { x, y } = point_on_a_whole_pixel(
        Point {
            x: area.x,
            y: area.y,
        },
        scale,
    );
    let Point {
        x: right,
        y: bottom,
    } = point_on_a_whole_pixel(far_corner, scale);
    Area {
        x,
        y,
        width: right - x,
        height: bottom - y,
    }
}

#[must_use]
pub fn whole_pixels_of(length_in_points: f32, scale: f32) -> f32 {
    (length_in_points * scale).round().max(1.0)
}

#[must_use]
pub fn whole_pixels_in(length_in_points: f32, scale: f32) -> f32 {
    (length_in_points * scale).floor().max(1.0)
}
