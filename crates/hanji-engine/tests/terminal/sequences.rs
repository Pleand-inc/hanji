#![cfg(test)]

use hanji_engine::terminal::{Attribute, Color, Look};

use crate::history::{history_of, numbered_lines};
use crate::reading::{
    after, cursor_of, full_of_letters, look_at, margins_of, numbers, row_of, rows_in, rows_of, to,
};

#[test]
fn one_sequence_changes_each_mode_that_it_lists_and_skips_an_unknown_number_alone() {
    let set = "\x1B[2;4r\x1B[?7l\x1B[?6;9999;7h";
    assert_eq!(cursor_of(&after((10, 6), set)), (2, 1));
    assert!(after((10, 6), &format!("{set}abcdefghij")).is_a_wrap_pending());
    let taken_away = after((10, 6), &format!("{set}\x1B[?6;9999;7labcdefghij"));
    assert_eq!(cursor_of(&taken_away), (1, 10));
    assert!(!taken_away.is_a_wrap_pending());
}

#[test]
fn the_modes_of_one_sequence_change_in_the_order_of_the_list() {
    let terminal = after((10, 6), "\x1B[3;4H\x1B[?1048;47h\x1B[5;5H\x1B[?47;1048l");
    assert_eq!(cursor_of(&terminal), (3, 4));
}

#[test]
fn a_number_past_every_limit_stops_at_the_edge() {
    let terminal = after((80, 24), "\x1B[99999999999999999999C");
    assert_eq!(cursor_of(&terminal), (1, 80));
    assert_eq!(cursor_of(&after((80, 24), "\x1B[65537C")), (1, 80));
}

#[test]
fn a_sequence_with_one_parameter_or_one_intermediate_byte_too_many_has_no_effect() {
    let with_semicolons = "1;".repeat(24);
    let with_colons = "1;1:".repeat(12);
    let terminal = after(
        (80, 24),
        &format!("\x1B[{with_semicolons}31m\x1B[{with_colons}31m\x1B[4$$$mx"),
    );
    assert_eq!(look_at(&terminal, 1, 1), Look::default());
}

#[test]
fn a_sequence_with_24_parameters_takes_effect() {
    let terminal = after((80, 24), &format!("\x1B[{}31mx", "0;".repeat(23)));
    assert_eq!(look_at(&terminal, 1, 1).text, Color::OfThePalette(1));
}

#[test]
fn zero_and_nothing_count_as_one() {
    assert_eq!(cursor_of(&after((80, 24), "\x1B[0C\x1B[C")), (1, 3));
    assert_eq!(cursor_of(&after((80, 24), "\x1B[5;5H\x1B[0;0H")), (1, 1));
}

#[test]
fn an_empty_parameter_beside_a_given_one_is_the_default_of_its_sequence() {
    let terminal = after((80, 24), "\x1B[1m\x1B[3;3H\x1B[;5H\x1B[;31mx");
    assert_eq!(row_of(&terminal, 1), "....x");
    let look = look_at(&terminal, 1, 5);
    assert_eq!(look.text, Color::OfThePalette(1));
    assert!(!look.has(Attribute::Bold));
}

#[test]
fn an_erasure_without_a_parameter_goes_from_the_cursor_on() {
    let text = format!("{}{}\x1B[J", full_of_letters(5, 4), to(3, 3));
    assert_eq!(rows_of(&after((5, 4), &text)), ["xxxxx", "xxxxx", "xx", ""]);
}

#[test]
fn a_character_is_repeated() {
    let terminal = after((80, 24), "-\x1B[9b");
    assert_eq!(row_of(&terminal, 1), "-".repeat(10));
    assert_eq!(cursor_of(&terminal), (1, 11));
}

#[test]
fn a_character_is_repeated_at_most_as_often_as_there_are_columns() {
    let terminal = after((80, 24), "-\x1B[65535b");
    assert_eq!(
        rows_in(&terminal, 1, 3),
        ["-".repeat(80), "-".to_owned(), String::new()]
    );
}

#[test]
fn nothing_is_repeated_before_the_first_character_and_after_a_reset() {
    assert_eq!(row_of(&after((80, 24), "\x1B[9b"), 1), "");
    assert_eq!(row_of(&after((80, 24), "-\x1Bc\x1B[9b"), 1), "");
}

#[test]
fn a_repeated_character_is_repeated_as_it_was_shown() {
    assert_eq!(row_of(&after((80, 24), "\x1B(0q\x1B(B\x1B[2b"), 1), "───");
}

#[test]
fn a_repeated_character_has_the_look_that_is_in_use() {
    let terminal = after((80, 24), "-\x1B[31m\x1B[2b");
    assert_eq!(row_of(&terminal, 1), "---");
    let colors = [1, 2, 3].map(|column| look_at(&terminal, 1, column).text);
    let red = Color::OfThePalette(1);
    assert_eq!(colors, [Color::Default, red, red]);
}

#[test]
fn a_scroll_without_measure_empties_the_screen() {
    let full = format!("{}{}", numbered_lines(30), full_of_letters(80, 24));
    let before = history_of(&after((80, 24), &full));
    assert_eq!(before, numbers(1, 6));
    for (scroll, rows_that_leave) in [("\x1B[2147483647S", 24), ("\x1B[2147483647T", 0)] {
        let terminal = after((80, 24), &format!("{full}{scroll}"));
        assert_eq!(rows_of(&terminal), vec![""; 24], "{scroll:?}");
        assert_eq!(
            history_of(&terminal),
            [before.clone(), vec!["x".repeat(80); rows_that_leave]].concat(),
            "{scroll:?}"
        );
    }
}

#[test]
fn an_insertion_and_a_deletion_without_measure_stop_at_the_screen_and_at_the_row() {
    let full = format!("{}{}", numbered_lines(30), full_of_letters(80, 24));
    for of_rows in ["\x1B[2147483647L", "\x1B[2147483647M"] {
        let terminal = after((80, 24), &format!("{full}\x1B[H{of_rows}"));
        assert_eq!(rows_of(&terminal), vec![""; 24], "{of_rows:?}");
        assert_eq!(history_of(&terminal), numbers(1, 6), "{of_rows:?}");
    }
    for of_cells in ["\x1B[2147483647@", "\x1B[2147483647P"] {
        let terminal = after((80, 24), &format!("{full}\x1B[H{of_cells}"));
        assert_eq!(row_of(&terminal, 1), "", "{of_cells:?}");
        assert_eq!(
            rows_in(&terminal, 2, 24),
            vec!["x".repeat(80); 23],
            "{of_cells:?}"
        );
        assert_eq!(history_of(&terminal), numbers(1, 6), "{of_cells:?}");
    }
}

#[test]
fn a_count_of_65535_gives_what_the_count_80_gives_on_a_screen_of_80_by_24() {
    let full = full_of_letters(80, 24);
    for last in ["S", "T", "L", "M", "@", "P", "X", "b"] {
        let with_the_count = |count: u32| {
            let terminal = after((80, 24), &format!("{full}\x1B[3;5H\x1B[{count}{last}"));
            (rows_of(&terminal), cursor_of(&terminal))
        };
        assert_eq!(with_the_count(65_535), with_the_count(80), "{last}");
    }
}

#[test]
fn a_known_last_byte_with_another_mark_or_an_intermediate_byte_is_not_the_known_one() {
    let terminal = after((80, 24), "\x1B[>4;2m\x1B[?4m\x1B[4$mx");
    assert_eq!(look_at(&terminal, 1, 1), Look::default());
}

#[test]
fn a_sequence_with_a_colon_that_is_no_look_has_no_effect() {
    let saved_elsewhere = "\x1B[3;4H\x1B7\x1B[H";
    let terminal = after(
        (80, 24),
        &format!("{saved_elsewhere}\x1B[5:6H\x1B[4:4h\x1B[2:3r\x1B[1:2u"),
    );
    assert_eq!(cursor_of(&terminal), (1, 1));
    assert_eq!(margins_of(&terminal), (1, 24));
}

#[test]
fn sequences_and_controls_without_a_meaning_leave_no_trace() {
    let terminal = after(
        (80, 24),
        "ab\x1B[5z\x1BZ\x1B#8\x1B[?9999h\x1B[3J\x1B[9J\x1B[9K\x1B[5g\x1B[5s\x01\x06\x10\x17\x19\x1C\x1Fx",
    );
    assert_eq!(row_of(&terminal, 1), "abx");
    assert_eq!(rows_in(&terminal, 2, 24), vec![""; 23]);
}

#[test]
fn a_sequence_with_more_parameters_than_it_takes_has_no_effect() {
    let start = "\x1B[2;1Hbelow\x1B[1;1Habcd\x1B[1;3H";
    let untouched = after((9, 5), &format!("{start}x"));
    for sequence in [
        "\x1B[1;2;3H",
        "\x1B[1;2;3f",
        "\x1B[1;2;3r",
        "\x1B[1;2A",
        "\x1B[1;2B",
        "\x1B[1;2C",
        "\x1B[1;2D",
        "\x1B[1;2E",
        "\x1B[1;2F",
        "\x1B[1;2G",
        "\x1B[1;2d",
        "\x1B[1;2J",
        "\x1B[1;2K",
        "\x1B[1;2L",
        "\x1B[1;2M",
        "\x1B[1;2P",
        "\x1B[1;2S",
        "\x1B[1;2T",
        "\x1B[1;2X",
        "\x1B[1;2Z",
        "\x1B[1;2@",
        "\x1B[1;2b",
        "\x1B[0;3g",
        "\x1B[1;2;3;4;5T",
        "\x1B[1!p",
    ] {
        let terminal = after((9, 5), &format!("{start}{sequence}x"));
        assert_eq!(rows_of(&terminal), rows_of(&untouched), "{sequence:?}");
        assert_eq!(cursor_of(&terminal), cursor_of(&untouched), "{sequence:?}");
    }
}

#[test]
fn an_empty_parameter_at_the_end_is_not_counted() {
    assert_eq!(cursor_of(&after((9, 5), "\x1B[2;C")), (1, 3));
    assert_eq!(cursor_of(&after((9, 5), "\x1B[2;3;H")), (2, 3));
    assert_eq!(cursor_of(&after((9, 5), "\x1B[2;;C")), (1, 1));
}

#[test]
fn the_saved_cursor_is_restored_whatever_the_parameters_are() {
    for restore in ["\x1B[5u", "\x1B[1;2;3u"] {
        let terminal = after((9, 5), &format!("\x1B[3;4H\x1B7\x1B[H{restore}"));
        assert_eq!(cursor_of(&terminal), (3, 4), "{restore:?}");
    }
}

#[test]
fn a_character_from_u_0080_to_u_009f_shows_nothing() {
    let terminal = after((80, 24), "a\u{80}\u{9b}31m\u{9f}");
    assert_eq!(row_of(&terminal, 1), "a31m");
}

#[test]
fn a_faulty_byte_is_shown_as_one_mark() {
    let mut terminal = after((80, 24), "");
    terminal.take(b"a\xFFb");
    assert_eq!(row_of(&terminal, 1), "a\u{fffd}b");
}
