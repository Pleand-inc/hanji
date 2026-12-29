#![cfg(test)]

use winsafe::{HwKbMouse, KEYBDINPUT, SendInput, co};

pub fn send(code: u16, flags: co::KEYEVENTF) {
    let input = HwKbMouse::Kb(KEYBDINPUT {
        wVk: co::VK::default(),
        wScan: code,
        dwFlags: flags,
        time: 0,
        dwExtraInfo: 0,
    });
    assert_eq!(SendInput(&[input]).unwrap(), 1);
}

pub fn strike(scan_code: u16) {
    send(scan_code, co::KEYEVENTF::SCANCODE);
    send(scan_code, co::KEYEVENTF::SCANCODE | co::KEYEVENTF::KEYUP);
}

pub fn strike_the_extended(scan_code: u16) {
    let extended = co::KEYEVENTF::SCANCODE | co::KEYEVENTF::EXTENDEDKEY;
    send(scan_code, extended);
    send(scan_code, extended | co::KEYEVENTF::KEYUP);
}
