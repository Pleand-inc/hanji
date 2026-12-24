#![cfg(test)]

use std::alloc::System;

use cap::Cap;
use hanji_engine::terminal::{Place, Size, Terminal};

#[global_allocator]
static SYSTEM: Cap<System> = Cap::new(System, usize::MAX);

const SIZE: Size = Size {
    columns: 80,
    rows: 24,
};
const LETTERS: usize = 100_000_000;
const LETTERS_OF_A_CALL: [u8; 1_000] = [b'a'; 1_000];
const MOST_BYTES_OF_A_TITLE_THAT_IS_READ: usize = 4_096;

struct OpenString {
    terminal: Terminal,
    most_bytes_held: usize,
}

impl OpenString {
    fn of_letters(opening: &str) -> Self {
        let mut terminal = Terminal::new(SIZE).unwrap();
        terminal.take(opening.as_bytes());
        let held_before = SYSTEM.allocated();
        let mut most_bytes_held = 0;
        for _ in 0..LETTERS / LETTERS_OF_A_CALL.len() {
            terminal.take(&LETTERS_OF_A_CALL);
            most_bytes_held = most_bytes_held.max(SYSTEM.allocated().saturating_sub(held_before));
        }
        Self {
            terminal,
            most_bytes_held,
        }
    }

    fn row_after(&mut self, end_and_text: &str) -> String {
        self.terminal.take(end_and_text.as_bytes());
        (0..SIZE.columns)
            .flat_map(|column| {
                let cell = self.terminal.cell(Place { row: 0, column }).unwrap();
                cell.points.as_slice().to_vec()
            })
            .collect()
    }
}

fn a_title_that_does_not_end_is_held_up_to_its_limit() {
    let mut title = OpenString::of_letters("\x1B]2;");
    assert!(title.most_bytes_held >= LETTERS_OF_A_CALL.len());
    assert!(title.most_bytes_held <= MOST_BYTES_OF_A_TITLE_THAT_IS_READ);
    assert_eq!(title.row_after("\x18x"), "x");
}

fn nothing_is_held_of_a_string_that_is_only_read_to_its_end() {
    for opening in ["\x1B_", "\x1B^", "\x1BX"] {
        let mut string = OpenString::of_letters(opening);
        assert_eq!(string.most_bytes_held, 0, "{opening:?}");
        assert_eq!(string.row_after("\x1B\\x"), "x", "{opening:?}");
    }
}

#[test]
fn an_open_string_takes_no_more_memory_than_its_limit() {
    a_title_that_does_not_end_is_held_up_to_its_limit();
    nothing_is_held_of_a_string_that_is_only_read_to_its_end();
}
