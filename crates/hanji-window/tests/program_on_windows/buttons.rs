#![cfg(test)]

use hanji_configuration::pipe::told::Button;
use winsafe::{HwKbMouse, MOUSEINPUT, SendInput, co};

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
