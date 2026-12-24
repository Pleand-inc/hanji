#![cfg(test)]

use hanji_engine::terminal::Terminal;

use crate::readings::{Reading, reading_of};

const PRIVATE_MODES: [u16; 19] = [
    1, 6, 7, 12, 25, 47, 66, 1000, 1002, 1003, 1004, 1006, 1007, 1047, 1048, 1049, 2004, 2026, 2027,
];
const OTHER_SETTINGS: &str = "\x1B[4$p\x1B[?u\x1BP$qm\x1B\\\x1BP$q q\x1B\\\x1BP$qr\x1B\\";

pub fn reading_whatever_the_calls(terminal: &Terminal) -> Reading {
    Reading {
        numbers_of_the_calls: String::new(),
        ..reading_of(terminal)
    }
}

pub fn settings_of(terminal: &mut Terminal) -> String {
    for mode in PRIVATE_MODES {
        terminal.take(format!("\x1B[?{mode}$p").as_bytes());
    }
    terminal.take(OTHER_SETTINGS.as_bytes());
    String::from_utf8(terminal.take_the_replies()).unwrap()
}
