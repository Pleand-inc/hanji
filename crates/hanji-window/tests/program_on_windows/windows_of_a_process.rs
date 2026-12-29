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

pub fn visible_windows_from_the_front() -> Vec<String> {
    let in_front = HWND::GetForegroundWindow();
    let mut windows = Vec::new();
    EnumWindows(|window| {
        if window.IsWindowVisible() {
            let (_, process) = window.GetWindowThreadProcessId();
            let title = window.GetWindowText().unwrap_or_default();
            let edges = window.GetWindowRect().unwrap_or_default();
            let has_the_keyboard = in_front.as_ref() == Some(&window);
            windows.push(format!(
                "process {process} {title:?} from {},{} to {},{}, has the keyboard: {has_the_keyboard}",
                edges.left, edges.top, edges.right, edges.bottom
            ));
        }
        true
    })
    .unwrap();
    windows
}
