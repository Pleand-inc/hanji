#![cfg(test)]

use winsafe::{HWND, POINT, SIZE, SetCursorPos};

use super::stage::{Stage, wait_until};
use super::windows_of_a_process::visible_windows_of;

pub struct PictureOnTheScreen {
    pub window: HWND,
    origin: POINT,
}

impl PictureOnTheScreen {
    pub fn of_the_window(stage: &Stage) -> Self {
        let mut window = None;
        wait_until(|| {
            window = visible_windows_of(stage.hanji.id()).pop();
            window.is_some()
        });
        let window = window.unwrap();
        let origin = window.ClientToScreen(POINT::default()).unwrap();
        Self { window, origin }
    }

    pub fn of_the_window_moved_to(stage: &Stage, corner: POINT, size: SIZE) -> Self {
        let there = Self::of_the_window(stage);
        there.window.MoveWindow(corner, size, true).unwrap();
        Self::of_the_window(stage)
    }

    pub fn width_and_height(&self) -> (i32, i32) {
        let picture = self.window.GetClientRect().unwrap();
        (picture.right, picture.bottom)
    }

    pub fn point_at(&self, (x, y): (i32, i32)) {
        SetCursorPos(self.origin.x + x, self.origin.y + y).unwrap();
    }
}
