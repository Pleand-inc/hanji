#![cfg(test)]

use std::env;
use std::fs::File;
use std::process::Command;

use super::stage::{Stage, wait_until};

const FILE_OF_THE_ONE_KEYBOARD: &str = "hanji-keyboard-of-the-tests";

pub fn come_to_the_front(stage: &Stage) {
    let activation = format!(
        "(New-Object -ComObject WScript.Shell).AppActivate({})",
        stage.hanji.id()
    );
    let is_in_front = || {
        Command::new("powershell")
            .args(["-NoProfile", "-Command", &activation])
            .output()
            .unwrap();
        stage.last_state(|_| true).is_active
    };
    assert!(wait_until(is_in_front));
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
