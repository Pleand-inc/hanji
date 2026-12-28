use hanji_configuration::pipe::shape::Point;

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
