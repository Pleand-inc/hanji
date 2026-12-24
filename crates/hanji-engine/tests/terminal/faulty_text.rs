#![cfg(test)]

use hanji_engine::terminal::{Attribute, Look, Terminal};

use crate::reading::{after_bytes, cursor_of, look_at, rows_in, rows_of};

const MARK: &str = "\u{fffd}";

fn after_text(bytes: &[u8]) -> Terminal {
    after_bytes((80, 24), bytes)
}

#[test]
fn a_sequence_that_begins_inside_a_character_leaves_a_mark_and_takes_effect() {
    let terminal = after_text(b"\xED\x95\x1B[1mb");
    assert_eq!(rows_in(&terminal, 1, 2), ["\u{fffd}b", ""]);
    assert_eq!(look_at(&terminal, 1, 1), Look::default());
    assert_eq!(
        look_at(&terminal, 1, 2),
        Look::default().with(Attribute::Bold)
    );
}

#[test]
fn a_byte_that_is_not_allowed_after_the_first_one_is_shown_as_a_mark_of_its_own() {
    let terminal = after_text(b"\xE0\x80\x80\r\n\xED\xA0\x80\r\n\xF4\x90\x80\x80");
    assert_eq!(
        rows_in(&terminal, 1, 4),
        [
            MARK.repeat(3),
            MARK.repeat(3),
            MARK.repeat(4),
            String::new()
        ]
    );
}

#[test]
fn the_byte_9b_begins_no_sequence() {
    let terminal = after_text(b"\x9B31m");
    assert_eq!(rows_in(&terminal, 1, 2), ["\u{fffd}31m", ""]);
    for column in 1..=4 {
        assert_eq!(look_at(&terminal, 1, column), Look::default(), "{column}");
    }
}

#[test]
fn the_byte_9c_inside_a_character_of_a_title_does_not_end_it() {
    let terminal = after_text(b"\x1B]2;\xED\x95\x9C\x1B\\");
    assert_eq!(terminal.title(), "한");
    assert_eq!(rows_of(&terminal), vec![""; 24]);
}

#[test]
fn no_control_of_eight_bits_moves_the_cursor_opens_a_string_or_sets_a_tab_stop() {
    let mut terminal = after_text(b"\x84x\x85x\x88x\x8Dx\x90x\x9Dx\xC2\x85x\xC2\x90x\xC2\x9Dx");
    assert_eq!(
        rows_in(&terminal, 1, 2),
        [format!("{}xxx", "\u{fffd}x".repeat(6)), String::new()]
    );
    terminal.take(b"\r\t");
    assert_eq!(cursor_of(&terminal), (1, 9));
    terminal.take(b"\t");
    assert_eq!(cursor_of(&terminal), (1, 17));
}
