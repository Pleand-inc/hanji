#![cfg(test)]

use std::alloc::System;

use cap::Cap;
use hanji_engine::terminal::{Size, Terminal};

#[global_allocator]
static SYSTEM: Cap<System> = Cap::new(System, usize::MAX);

const SIZE: Size = Size {
    columns: 80,
    rows: 24,
};
const MOST_BYTES: usize = 4_194_304;
const MOST_LINES: usize = 10_000;
const LINES_BELOW_EACH_LIMIT: usize = 1_000;
const LINES_PAST_THE_LIMIT_IN_BYTES: usize = 50_000;

fn line_in_which_each_letter_has_another_look_and_another_link() -> String {
    let two_letters = concat!(
        "\x1B[31m\x1B]8;id=1;https://example.com\x1B\\a",
        "\x1B[32m\x1B]8;id=2;https://example.com\x1B\\b"
    );
    format!("{}\r\n", two_letters.repeat(40))
}

fn terminal_after_lines(count: usize) -> Terminal {
    let line = line_in_which_each_letter_has_another_look_and_another_link();
    let mut terminal = Terminal::new(SIZE).unwrap();
    for _ in 0..count {
        terminal.take(line.as_bytes());
    }
    terminal
}

fn bytes_that_clearing_the_history_gives_back(terminal: &mut Terminal) -> usize {
    let held = SYSTEM.allocated();
    terminal.take(b"\x1B[3J");
    assert_eq!(terminal.count_of_lines_of_the_history(), 0);
    held - SYSTEM.allocated()
}

#[test]
fn the_history_counts_each_byte_that_is_reserved_for_it() {
    for lines in [LINES_BELOW_EACH_LIMIT, LINES_PAST_THE_LIMIT_IN_BYTES] {
        let mut terminal = terminal_after_lines(lines);
        assert!(terminal.count_of_lines_of_the_history() < MOST_LINES);
        let counted = terminal.bytes_of_the_history();
        let reserved = bytes_that_clearing_the_history_gives_back(&mut terminal);
        assert_eq!(counted, reserved, "{lines}");
        assert!(reserved <= MOST_BYTES, "{lines}");
    }
}
