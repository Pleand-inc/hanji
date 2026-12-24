#![cfg(test)]

use hanji_engine::terminal::{Attribute, Color, Look, Terminal, Underline};

use crate::reading::{after, cursor_of, look_at, rows_in, rows_of};

fn after_text(text: &str) -> Terminal {
    after((80, 24), text)
}

fn assert_that_only(terminal: &Terminal, letter: &str, look: Look) {
    assert_eq!(rows_in(terminal, 1, 1), [letter]);
    assert_eq!(rows_in(terminal, 2, 24), vec![""; 23]);
    assert_eq!(look_at(terminal, 1, 1), look);
}

#[test]
fn a_control_inside_a_cursor_movement_is_carried_out_and_the_movement_goes_on() {
    for (text, place) in [
        ("\x1B[2\nC", (2, 3)),
        ("\x1B[1;5H\x1B[2\rC", (1, 3)),
        ("\x1B\n[2C", (2, 3)),
    ] {
        assert_eq!(cursor_of(&after_text(text)), place, "{text:?}");
    }
}

#[test]
fn nul_and_7f_in_text_in_a_look_and_in_a_title_change_nothing() {
    let terminal = after_text("a\0b\x7F\x1B[3\x001\x7Fmc\x1B]2;t\0\x7Fu\x1B\\");
    assert_eq!(rows_in(&terminal, 1, 2), ["abc", ""]);
    assert_eq!(look_at(&terminal, 1, 1), Look::default());
    assert_eq!(look_at(&terminal, 1, 2), Look::default());
    assert_eq!(look_at(&terminal, 1, 3).text, Color::OfThePalette(1));
    assert_eq!(terminal.title(), "tu");
}

#[test]
fn nul_and_7f_leave_a_pending_wrap() {
    let terminal = after((10, 3), "abcdefghij\0\x7Fx");
    assert_eq!(rows_of(&terminal), ["abcdefghij", "x", ""]);
}

#[test]
fn a_title_that_another_sequence_cuts_off_is_not_set_and_that_sequence_takes_effect() {
    let terminal = after_text("\x1B]2;one\x1B\\\x1B]2;two\x1B[1mx");
    assert_eq!(terminal.title(), "one");
    assert_that_only(&terminal, "x", Look::default().with(Attribute::Bold));
}

#[test]
fn text_that_begins_inside_a_control_sequence_is_shown_and_the_sequence_has_no_effect() {
    let terminal = after_text("\x1B[3한");
    assert_that_only(&terminal, "한", Look::default());
    assert_eq!(cursor_of(&terminal), (1, 3));
}

#[test]
fn can_and_sub_end_each_kind_of_sequence_without_an_effect() {
    for open in ["\x1B[31", "\x1B]2;two", "\x1BP$qm"] {
        for end in ["\x18", "\x1A"] {
            let mut terminal = after_text(&format!("\x1B]2;one\x1B\\{open}{end}m"));
            assert_that_only(&terminal, "m", Look::default());
            assert_eq!(terminal.title(), "one", "{open:?} {end:?}");
            assert!(terminal.take_the_replies().is_empty(), "{open:?} {end:?}");
        }
    }
}

#[test]
fn can_and_sub_in_text_show_nothing() {
    let terminal = after_text("a\x1Ab\x18c");
    assert_eq!(rows_in(&terminal, 1, 2), ["abc", ""]);
}

#[test]
fn escape_ends_a_control_sequence_and_a_dcs_and_begins_another_sequence() {
    let mut terminal = after_text("\x1B[3\x1B[1m\x1BP$qm\x1B[4mx");
    let mut look = Look::default().with(Attribute::Bold);
    look.underline = Underline::Straight;
    assert_that_only(&terminal, "x", look);
    assert_eq!(terminal.take_the_replies(), b"");
}

#[test]
fn a_title_of_a_million_bytes_is_not_set_and_the_text_behind_it_is_shown() {
    let title = "a".repeat(1_000_000 - "\x1B]2;\x1B\\".len());
    let terminal = after_text(&format!("\x1B]2;one\x1B\\\x1B]2;{title}\x1B\\x"));
    assert_eq!(terminal.title(), "one");
    assert_that_only(&terminal, "x", Look::default());
}
