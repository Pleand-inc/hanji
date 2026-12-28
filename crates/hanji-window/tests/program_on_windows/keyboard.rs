#![cfg(test)]

use winsafe::co;

use super::strokes::{send, strike};

pub const SHIFT: u16 = 0x2A;
pub const CONTROL: u16 = 0x1D;
pub const ENTER: u16 = 0x1C;
pub const A: u16 = 0x1E;
pub const C: u16 = 0x2E;
pub const ALT: u16 = 0x38;
pub const LEFT_ARROW: u16 = 0x4B;

pub struct HeldDown {
    scan_code: u16,
}

impl HeldDown {
    pub fn from_now_on(scan_code: u16) -> Self {
        down(scan_code);
        Self { scan_code }
    }
}

impl Drop for HeldDown {
    fn drop(&mut self) {
        up(self.scan_code);
    }
}

pub fn down(scan_code: u16) {
    send(scan_code, co::KEYEVENTF::SCANCODE);
}

pub fn up(scan_code: u16) {
    send(scan_code, co::KEYEVENTF::SCANCODE | co::KEYEVENTF::KEYUP);
}

pub fn strike_with(held: u16, scan_code: u16) {
    down(held);
    strike(scan_code);
    up(held);
}
