use hanji_configuration::pipe::told::Button;

use crate::pixel::Pixel;

const MOST_PRESSES_IN_A_ROW: u8 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Press {
    pub button: Button,
    pub pixel: Pixel,
    pub milliseconds: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AreaOfADoubleClick {
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DoubleClick {
    pub milliseconds: u32,
    pub area: AreaOfADoubleClick,
}

#[derive(Debug, Default)]
pub struct Presses {
    last: Option<(Press, u8)>,
}

impl AreaOfADoubleClick {
    fn around(self, middle: Pixel, other: Pixel) -> bool {
        let is_within = |one: i16, another: i16, length: i32| {
            (i32::from(one) - i32::from(another)).abs() * 2 <= length
        };
        is_within(middle.x, other.x, self.width) && is_within(middle.y, other.y, self.height)
    }
}

impl DoubleClick {
    fn joins(self, before: Press, press: Press) -> bool {
        before.button == press.button
            && press.milliseconds.saturating_sub(before.milliseconds)
                <= u64::from(self.milliseconds)
            && self.area.around(before.pixel, press.pixel)
    }
}

impl Presses {
    pub fn count(&mut self, press: Press, longest: DoubleClick) -> u8 {
        let count = self
            .last
            .filter(|(before, _)| longest.joins(*before, press))
            .map_or(0, |(_, count)| count % MOST_PRESSES_IN_A_ROW)
            + 1;
        self.last = Some((press, count));
        count
    }
}
