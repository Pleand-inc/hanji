#![cfg(test)]

use winsafe::{EnumWindows, HWND};

pub fn visible_windows_of(process: u32) -> Vec<HWND> {
    let mut windows = Vec::new();
    EnumWindows(|window| {
        let (_, owner) = window.GetWindowThreadProcessId();
        if owner == process && window.IsWindowVisible() {
            windows.push(window);
        }
        true
    })
    .unwrap();
    windows
}
