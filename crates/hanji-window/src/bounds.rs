use crate::extent::Extent;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bounds {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FramedPicture {
    pub bounds: Bounds,
    pub picture: Extent,
}

impl Bounds {
    #[must_use]
    pub fn width(self) -> i32 {
        self.right - self.left
    }

    #[must_use]
    pub fn height(self) -> i32 {
        self.bottom - self.top
    }

    fn moved_to(self, (left, top): (i32, i32)) -> Self {
        Self {
            left,
            top,
            right: left + self.width(),
            bottom: top + self.height(),
        }
    }

    fn no_larger_than(self, room: Self) -> Self {
        Self {
            right: self.left + self.width().min(room.width()),
            bottom: self.top + self.height().min(room.height()),
            ..self
        }
    }

    fn moved_into(self, room: Self) -> Self {
        self.moved_to((
            self.left.min(room.right - self.width()).max(room.left),
            self.top.min(room.bottom - self.height()).max(room.top),
        ))
    }

    fn with_its_corner_in(self, room: Self) -> Self {
        self.moved_to((self.left.max(room.left), self.top.max(room.top)))
    }
}

impl FramedPicture {
    #[must_use]
    pub fn around(self, picture: Extent) -> Bounds {
        let more = |now: u16, then: u16| i32::from(then) - i32::from(now);
        Bounds {
            right: self.bounds.right + more(self.picture.width, picture.width),
            bottom: self.bounds.bottom + more(self.picture.height, picture.height),
            ..self.bounds
        }
    }

    #[must_use]
    pub fn opened_in(self, room: Bounds, scale: f32) -> Bounds {
        self.around(Extent::of_the_first_picture(scale))
            .no_larger_than(room)
            .moved_into(room)
    }

    #[must_use]
    pub fn put_back_in(self, room: Bounds, picture: Extent) -> Bounds {
        self.around(picture).moved_into(room)
    }

    #[must_use]
    pub fn on_the_same_middle(self, picture: Extent, room: Bounds) -> Bounds {
        let around = self.around(picture);
        let corner = (
            self.bounds.left + (self.bounds.width() - around.width()) / 2,
            self.bounds.top + (self.bounds.height() - around.height()) / 2,
        );
        around.moved_to(corner).with_its_corner_in(room)
    }
}
