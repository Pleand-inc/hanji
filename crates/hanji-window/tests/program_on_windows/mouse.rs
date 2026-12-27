#![cfg(test)]

use hanji_configuration::pipe::told::Button;
use winsafe::{HWND, HwKbMouse, MOUSEINPUT, POINT, SIZE, SendInput, SetCursorPos, co};

use super::stage::Stage;
use super::windows_of_a_process::visible_windows_of;

pub struct PictureOnTheScreen {
    pub window: HWND,
    origin: POINT,
}

fn send(flags: co::MOUSEEVENTF, turn: i32) {
    let input = HwKbMouse::Mouse(MOUSEINPUT {
        dx: 0,
        dy: 0,
        mouseData: turn.cast_unsigned(),
        dwFlags: flags,
        time: 0,
        dwExtraInfo: 0,
    });
    assert_eq!(SendInput(&[input]).unwrap(), 1);
}

pub fn press(button: Button) {
    let down = match button {
        Button::Left => co::MOUSEEVENTF::LEFTDOWN,
        Button::Right => co::MOUSEEVENTF::RIGHTDOWN,
        Button::Middle | Button::Other(_) => co::MOUSEEVENTF::MIDDLEDOWN,
    };
    send(down, 0);
}

pub fn release(button: Button) {
    let up = match button {
        Button::Left => co::MOUSEEVENTF::LEFTUP,
        Button::Right => co::MOUSEEVENTF::RIGHTUP,
        Button::Middle | Button::Other(_) => co::MOUSEEVENTF::MIDDLEUP,
    };
    send(up, 0);
}

pub fn click(button: Button) {
    press(button);
    release(button);
}

pub fn turn_the_wheel(by: i32) {
    send(co::MOUSEEVENTF::WHEEL, by);
}

impl PictureOnTheScreen {
    pub fn of_the_window_moved_to(stage: &Stage, corner: POINT, size: SIZE) -> Self {
        let window = visible_windows_of(stage.hanji.id()).pop().unwrap();
        window.MoveWindow(corner, size, true).unwrap();
        let origin = window.ClientToScreen(POINT::default()).unwrap();
        Self { window, origin }
    }

    pub fn point_at(&self, (x, y): (i32, i32)) {
        SetCursorPos(self.origin.x + x, self.origin.y + y).unwrap();
    }
}
