use hanji_configuration::pipe::shape::Point;
use hanji_configuration::whole_numbers::nearest_whole;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pixel {
    pub x: i16,
    pub y: i16,
}

impl Pixel {
    #[must_use]
    pub fn in_points(self, scale: f32) -> Point {
        Point {
            x: f32::from(self.x) / scale,
            y: f32::from(self.y) / scale,
        }
    }
}

#[must_use]
pub fn nearest_pixel_to(point: Point, scale: f32) -> (i32, i32) {
    (
        nearest_whole(point.x * scale).into(),
        nearest_whole(point.y * scale).into(),
    )
}
