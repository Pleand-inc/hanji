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
const LETTERS_OF_A_CALL: usize = 1_000_000;
const CALLS: usize = 100;
const CLIPBOARD: (&str, usize) = ("\x1B]52;c;", 1_400_000);
const REQUEST_FOR_A_SETTING: (&str, usize) = ("\x1BP$q", 4_096);

fn first_row_of(terminal: &Terminal) -> String {
    (0..SIZE.columns)
        .filter_map(|column| terminal.cell(Place { row: 0, column }))
        .flat_map(|cell| cell.points.as_slice().to_vec())
        .collect()
}

#[test]
fn a_clipboard_and_a_dcs_that_do_not_end_take_no_more_memory_than_their_limits() {
    let letters = vec![b'a'; LETTERS_OF_A_CALL];
    for (opening, limit) in [CLIPBOARD, REQUEST_FOR_A_SETTING] {
        let mut terminal = Terminal::new(SIZE).unwrap();
        SYSTEM.set_limit(SYSTEM.allocated() + limit).unwrap();
        terminal.take(opening.as_bytes());
        for _ in 0..CALLS {
            terminal.take(&letters);
        }
        SYSTEM.set_limit(usize::MAX).unwrap();
        assert!(!terminal.lacked_memory(), "{opening:?}");
        terminal.take(b"\x18x");
        assert_eq!(first_row_of(&terminal), "x", "{opening:?}");
        assert_eq!(terminal.take_the_copied_text(), None, "{opening:?}");
    }
}
