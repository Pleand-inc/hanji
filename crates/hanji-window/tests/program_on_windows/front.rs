#![cfg(test)]

use std::env;
use std::fs::File;
use std::process::Command;

use winsafe::{HWND, HwKbMouse, MOUSEINPUT, SendInput, co};

use super::stage::{Stage, wait_until};
use super::windows_of_a_process::visible_windows_of;

const FILE_OF_THE_ONE_KEYBOARD: &str = "hanji-keyboard-of-the-tests";

pub fn process_and_title_of_what_is_in_front() -> Option<(u32, String)> {
    let window = HWND::GetForegroundWindow()?;
    let (_, process) = window.GetWindowThreadProcessId();
    Some((process, window.GetWindowText().unwrap_or_default()))
}

fn is_in_front(process: u32) -> bool {
    process_and_title_of_what_is_in_front().is_some_and(|(in_front, _)| in_front == process)
}

pub fn give_the_last_input_without_a_move_or_a_press() {
    let input = HwKbMouse::Mouse(MOUSEINPUT {
        dx: 0,
        dy: 0,
        mouseData: 0,
        dwFlags: co::MOUSEEVENTF::default(),
        time: 0,
        dwExtraInfo: 0,
    });
    assert_eq!(SendInput(&[input]).unwrap(), 1);
}

fn ask_for_the_front(process: u32) {
    give_the_last_input_without_a_move_or_a_press();
    for window in visible_windows_of(process) {
        window.SetForegroundWindow();
    }
    if is_in_front(process) {
        return;
    }
    let activation = format!("(New-Object -ComObject WScript.Shell).AppActivate({process})");
    Command::new("powershell")
        .args(["-NoProfile", "-Command", &activation])
        .output()
        .unwrap();
}

pub fn come_to_the_front(stage: &Stage) {
    let process = stage.hanji.id();
    let has_come = wait_until(|| {
        ask_for_the_front(process);
        is_in_front(process) && stage.last_state(|_| true).is_active
    });
    let in_front = process_and_title_of_what_is_in_front();
    assert!(has_come, "in front is {in_front:?}");
}

pub fn alone_at_the_keyboard(name: &str, test: impl FnOnce(&Stage)) {
    let keyboard = File::create(env::temp_dir().join(FILE_OF_THE_ONE_KEYBOARD)).unwrap();
    keyboard.lock().unwrap();
    let stage = Stage::open(name);
    come_to_the_front(&stage);
    test(&stage);
    drop(stage);
    keyboard.unlock().unwrap();
}
