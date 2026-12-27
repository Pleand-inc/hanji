use hanji_configuration::pipe::shape::Size;
use hanji_configuration::whole_numbers::nearest_whole;

const POINTS_OF_THE_FIRST_PICTURE: Size = Size {
    width: 1200.0,
    height: 800.0,
};
const POINTS_OF_THE_SMALLEST_PICTURE: Size = Size {
    width: 480.0,
    height: 320.0,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Extent {
    pub width: u16,
    pub height: u16,
}

impl Extent {
    #[must_use]
    pub fn of_the_points(points: Size, scale: f32) -> Self {
        Self {
            width: nearest_whole(points.width * scale),
            height: nearest_whole(points.height * scale),
        }
    }

    #[must_use]
    pub fn of_the_first_picture(scale: f32) -> Self {
        Self::of_the_points(POINTS_OF_THE_FIRST_PICTURE, scale)
    }

    #[must_use]
    pub fn in_points(self, scale: f32) -> Size {
        Size {
            width: f32::from(self.width) / scale,
            height: f32::from(self.height) / scale,
        }
    }

    #[must_use]
    pub fn to_put_back(self, scale: f32) -> Option<Self> {
        let smallest = Self::of_the_points(POINTS_OF_THE_SMALLEST_PICTURE, scale);
        let put_back = Self {
            width: self.width.max(smallest.width),
            height: self.height.max(smallest.height),
        };
        (put_back != self).then_some(put_back)
    }
}
