#![cfg(test)]

use hanji_engine::terminal::{Color, Terminal, Underline};

use crate::reading::{after, cursor_of, ends_softly, look_at, row_of, rows_of, to};

const TEN: &str = "abcdefghij";
const FIFTEEN: &str = "abcdefghijklmno";

fn on_a_line_of_15_letters(then: &str) -> Terminal {
    after((10, 5), &format!("{FIFTEEN}{then}"))
}

#[test]
fn a_full_row_leaves_the_cursor_in_the_last_column_with_a_pending_wrap() {
    let terminal = after((10, 3), TEN);
    assert_eq!(cursor_of(&terminal), (1, 10));
    assert!(terminal.is_a_wrap_pending());
    assert!(!ends_softly(&terminal, 1));
}

#[test]
fn a_line_feed_after_a_full_row_leaves_no_empty_row() {
    let terminal = after((10, 3), &format!("{TEN}\r\nx"));
    assert_eq!(rows_of(&terminal), [TEN, "x", ""]);
    assert!(!ends_softly(&terminal, 1));
}

#[test]
fn a_look_and_other_modes_leave_the_wrap_pending() {
    let terminal = after(
        (10, 3),
        &format!("{TEN}\x1B[31m\x1B[6n\x1B[?2004h\x1B[4l\x1B[?7hx"),
    );
    assert_eq!(rows_of(&terminal), [TEN, "x", ""]);
    assert_eq!(look_at(&terminal, 2, 1).text, Color::OfThePalette(1));
}

#[test]
fn what_drops_the_wrap_lets_the_next_character_stand_in_the_last_column() {
    for between in [
        "\x1B[1;10H",
        "\x1B[?7l",
        "\x1B[?7l\x1B[?7h",
        "\x1B[1K",
        "\x1B[2K",
        "\x1B[1J",
        "\x1B[2J",
        "\x1B[X",
        "\x1B[@",
        "\x1B[P",
    ] {
        let terminal = after((10, 3), &format!("{TEN}{between}x"));
        assert!(row_of(&terminal, 1).ends_with('x'), "{between:?}");
        assert_eq!(row_of(&terminal, 1).len(), 10, "{between:?}");
        assert_eq!(row_of(&terminal, 2), "", "{between:?}");
    }
}

fn place_of_the_x_in(terminal: &Terminal) -> Option<(usize, usize)> {
    rows_of(terminal)
        .iter()
        .enumerate()
        .find_map(|(row, text)| Some((row + 1, text.find('x')? + 1)))
}

#[test]
fn a_movement_drops_the_wrap_and_the_next_character_stands_where_it_leads() {
    for (movement, place) in [
        ("\x1B[A", (1, 10)),
        ("\x1BM", (1, 10)),
        ("\x1B[C", (2, 10)),
        ("\x1B[a", (2, 10)),
        ("\x1B[10G", (2, 10)),
        ("\x1B[10`", (2, 10)),
        ("\x1B[2d", (2, 10)),
        ("\x1B[2;10f", (2, 10)),
        ("\x1B[B", (3, 10)),
        ("\x1B[e", (3, 10)),
        ("\n", (3, 10)),
        ("\x0B", (3, 10)),
        ("\x0C", (3, 10)),
        ("\x1BD", (3, 10)),
        ("\x1B[D", (2, 9)),
        ("\x1B[Z", (2, 9)),
        ("\x08", (2, 9)),
        ("\x1B[F", (1, 1)),
        ("\r", (2, 1)),
        ("\x1B[E", (3, 1)),
        ("\x1BE", (3, 1)),
    ] {
        let terminal = after((10, 3), &format!("{}{TEN}{movement}x", to(2, 1)));
        assert_eq!(place_of_the_x_in(&terminal), Some(place), "{movement:?}");
    }
}

#[test]
fn an_erasure_of_the_character_in_the_last_column_drops_the_wrap() {
    let terminal = after((10, 3), &format!("{TEN}\x1B[X"));
    assert_eq!(row_of(&terminal, 1), "abcdefghi");
    assert_eq!(cursor_of(&terminal), (1, 10));
    assert!(!terminal.is_a_wrap_pending());
}

#[test]
fn the_end_of_a_link_and_a_title_leave_the_wrap_pending() {
    for osc in ["\x1B]8;;\x1B\\", "\x1B]2;one\x1B\\"] {
        let text = format!("\x1B]8;;https://example.com\x1B\\{TEN}{osc}x");
        assert_eq!(rows_of(&after((10, 3), &text)), [TEN, "x", ""], "{osc:?}");
    }
}

#[test]
fn a_movement_that_leads_nowhere_leaves_the_wrap_pending() {
    for movement in ["\t", "\x1B[I", "\x1B[3I"] {
        let terminal = after((10, 3), &format!("{TEN}{movement}x"));
        assert_eq!(rows_of(&terminal), [TEN, "x", ""], "{movement:?}");
    }
    let above_the_margins = after((10, 3), &format!("\x1B[2;3r{TEN}\x1BMx"));
    assert_eq!(rows_of(&above_the_margins), [TEN, "x", ""]);
}

#[test]
fn a_step_up_in_the_first_row_leaves_the_wrap_pending() {
    let terminal = after((10, 3), &format!("{TEN}\x1BMx"));
    assert_eq!(rows_of(&terminal), ["", "xbcdefghij", ""]);
}

#[test]
fn a_switch_back_by_the_older_sequences_leaves_the_wrap_pending() {
    for mode in ["1047", "47"] {
        let text = format!("\x1B[?{mode}h{TEN}\x1B[?{mode}lx");
        assert_eq!(rows_of(&after((10, 3), &text)), ["", "x", ""], "{mode}");
    }
}

#[test]
fn margins_and_rows_that_come_in_between_put_the_next_character_into_column_1() {
    for between in ["\x1B[1;2r", "\x1B[L", "\x1B[M"] {
        let terminal = after((10, 3), &format!("{TEN}{between}x"));
        assert!(row_of(&terminal, 1).starts_with('x'), "{between:?}");
        assert_eq!(cursor_of(&terminal), (1, 2), "{between:?}");
    }
}

#[test]
fn an_erasure_from_the_cursor_on_leaves_the_wrap_pending() {
    for erasure in ["\x1B[K", "\x1B[J"] {
        let terminal = after((10, 3), &format!("{TEN}{erasure}x"));
        assert_eq!(rows_of(&terminal), [TEN, "x", ""], "{erasure:?}");
    }
}

#[test]
fn a_line_goes_on_in_the_next_row() {
    let terminal = after((10, 3), "abcdefghijkl");
    assert_eq!(rows_of(&terminal), [TEN, "kl", ""]);
    assert!(ends_softly(&terminal, 1));
    assert!(!ends_softly(&terminal, 2));
}

#[test]
fn a_line_that_wraps_in_the_last_row_goes_on_after_the_scroll() {
    let terminal = after((10, 2), &format!("1\r\n{TEN}kl"));
    assert_eq!(rows_of(&terminal), [TEN, "kl"]);
    assert!(ends_softly(&terminal, 1));
    assert!(!ends_softly(&terminal, 2));
}

#[test]
fn a_character_in_the_last_column_replaces_the_one_there_while_wrapping_is_off() {
    let terminal = after((10, 3), "\x1B[?7labcdefghijkl");
    assert_eq!(rows_of(&terminal), ["abcdefghil", "", ""]);
}

#[test]
fn a_character_of_two_cells_goes_to_the_next_row_when_one_column_is_left() {
    let terminal = after((10, 3), "abcdefghi한");
    assert_eq!(rows_of(&terminal), ["abcdefghi", "한", ""]);
    assert!(ends_softly(&terminal, 1));
    assert_eq!(cursor_of(&terminal), (2, 3));
}

#[test]
fn a_character_of_two_cells_empties_the_last_cell_that_it_leaves() {
    let terminal = after((10, 3), &format!("{TEN}\x1B[1;10H한"));
    assert_eq!(rows_of(&terminal), ["abcdefghi", "한", ""]);
    assert!(ends_softly(&terminal, 1));
}

#[test]
fn the_cell_that_a_character_of_two_cells_leaves_has_the_whole_look() {
    let terminal = after((10, 3), "\x1B[4;44mabcdefghi한");
    assert_eq!(look_at(&terminal, 1, 10), look_at(&terminal, 2, 1));
}

#[test]
fn the_other_half_of_a_character_that_is_written_over_has_the_background_alone() {
    let terminal = after((10, 3), "\x1B[4;44m한\x1B[Hx");
    let left = look_at(&terminal, 1, 2);
    assert_eq!(left.background, Color::OfThePalette(4));
    assert_eq!(left.underline, Underline::None);
}

#[test]
fn a_character_of_two_cells_is_not_shown_in_one_column_while_wrapping_is_off() {
    let terminal = after((10, 3), "abcdefghi\x1B[?7l한x");
    assert_eq!(rows_of(&terminal), ["abcdefghix", "", ""]);
}

#[test]
fn an_erasure_after_a_full_row_takes_no_letter() {
    let text = format!("\x1B[31m{TEN}\x1B[m\x1B[K\x1B[Jx");
    let terminal = after((10, 3), &text);
    assert_eq!(rows_of(&terminal), [TEN, "x", ""]);
    assert_eq!(look_at(&terminal, 1, 10).text, Color::OfThePalette(1));
}

#[test]
fn an_erasure_of_the_screen_after_a_full_row_empties_the_rows_below() {
    let text = format!("\x1B[2;1Htwo\x1B[3;1Hthree\x1B[H{TEN}\x1B[J");
    assert_eq!(rows_of(&after((10, 3), &text)), [TEN, "", ""]);
}

#[test]
fn a_row_whose_last_cell_is_changed_ends_hard() {
    assert!(ends_softly(&on_a_line_of_15_letters(""), 1));
    for change in [
        "\x1B[1;5H\x1B[K",
        "\x1B[1;10H\x1B[X",
        "\x1B[1;10Hx\x1B[2;1H",
        "\x1B[1;3H\x1B[P",
        "\x1B[1;3H\x1B[@",
        "\x1B[1;3H\x1B[4hx",
    ] {
        let terminal = on_a_line_of_15_letters(change);
        assert!(!ends_softly(&terminal, 1), "{change:?}");
        assert_eq!(row_of(&terminal, 2), "klmno", "{change:?}");
    }
}

#[test]
fn a_row_whose_last_character_of_two_cells_loses_its_first_half_ends_hard() {
    let line = "abcdefgh한kl";
    assert!(ends_softly(&after((10, 3), line), 1));
    assert!(!ends_softly(
        &after((10, 3), &format!("{line}\x1B[1;9Hx")),
        1
    ));
}

#[test]
fn a_change_before_the_last_cell_leaves_the_end_of_the_row_soft() {
    for change in ["\x1B[1;9Hx", "\x1B[1;1H\x1B[9X", "\x1B[1;9H\x1B[1K"] {
        assert!(
            ends_softly(&on_a_line_of_15_letters(change), 1),
            "{change:?}"
        );
    }
}

#[test]
fn a_row_ends_hard_when_the_first_cell_of_its_continuation_is_changed() {
    for change in [
        "\x1B[1;1H\x1B[2;1H\x1B[2Kx",
        "\n\x1B[2;1Hother",
        "\x1B[2;1H\x1B[X",
        "\x1B[2;1H\x1B[P",
        "\x1B[2;1H\x1B[@",
        "\r\x1B[4hx",
        "\x1B[1;5H\x1B[2;1Hx",
        "\x1B[1;1H\x1B[J",
    ] {
        assert!(
            !ends_softly(&on_a_line_of_15_letters(change), 1),
            "{change:?}"
        );
    }
}

#[test]
fn a_row_ends_hard_when_its_continuation_moves_away() {
    for change in [
        "\x1B[L",
        "\x1B[M",
        "\x1B[2;5r\x1B[T",
        "\x1B[2;5r\x1B[S",
        "\x1B[1;2r\x1B[L",
    ] {
        let terminal = on_a_line_of_15_letters(&format!("\r\n\nthree\x1B[2;1H{change}"));
        let first_row_of_the_line = if row_of(&terminal, 1) == TEN { 1 } else { 2 };
        assert!(!ends_softly(&terminal, first_row_of_the_line), "{change:?}");
    }
}

#[test]
fn the_last_row_of_a_region_ends_hard_when_the_region_moves_away_from_its_continuation() {
    let line_in_the_rows_2_and_3 = format!("{}{FIFTEEN}\x1B[1;2r", to(2, 1));
    let up = after((10, 4), &format!("{line_in_the_rows_2_and_3}\x1B[S"));
    assert_eq!(rows_of(&up), [TEN, "", "klmno", ""]);
    assert!(!ends_softly(&up, 1));
    let deleted = after((10, 4), &format!("{line_in_the_rows_2_and_3}\x1B[H\x1B[M"));
    assert_eq!(rows_of(&deleted), [TEN, "", "klmno", ""]);
    assert!(!ends_softly(&deleted, 1));
}

#[test]
fn a_line_that_moves_as_a_whole_stays_one_line() {
    let up = after((10, 4), &format!("{}{FIFTEEN}\x1B[S", to(2, 1)));
    assert_eq!(rows_of(&up), [TEN, "klmno", "", ""]);
    assert!(ends_softly(&up, 1));
    let down = after((10, 4), &format!("{FIFTEEN}\x1B[H\x1BM"));
    assert_eq!(rows_of(&down), ["", TEN, "klmno", ""]);
    assert!(ends_softly(&down, 2));
}

#[test]
fn a_character_written_after_the_rows_moved_under_the_cursor_is_no_continuation() {
    let line_of_3_rows = format!("{TEN}{FIFTEEN}");
    let terminal = after((10, 6), &format!("{line_of_3_rows}\r\x1B[Tx"));
    assert_eq!(rows_of(&terminal), ["", TEN, "xbcdefghij", "klmno", "", ""]);
    assert!(!ends_softly(&terminal, 2));
    assert!(ends_softly(&terminal, 3));
}

#[test]
fn the_last_row_of_the_history_goes_on_while_its_continuation_is_the_first_of_the_screen() {
    for (change, goes_on) in [
        ("", true),
        ("\x1B[H\x1B[S", false),
        ("\x1B[?1049h\x1B[2J\x1B[H\x1BM", true),
        ("\x1B[2J\x1B[Hx", false),
        ("\x1B[H\x1B[2K", false),
        ("\x1B[Hx", false),
        ("\x1B[H\x1BM", false),
        ("\x1B[H\x1B[L", false),
        ("\x1B[H\x1B[M", false),
        ("\x1Bc", false),
    ] {
        let text = format!("{FIFTEEN}\r\n2\r\n3{change}");
        let terminal = after((10, 3), &text);
        assert_eq!(
            terminal.last_row_of_the_history_goes_on(),
            goes_on,
            "{change:?}"
        );
    }
}

#[test]
fn a_shell_that_writes_the_first_character_of_the_row_again_keeps_the_line() {
    let terminal = after((10, 3), &format!("{TEN}k\rk"));
    assert_eq!(rows_of(&terminal), [TEN, "k", ""]);
    assert!(ends_softly(&terminal, 1));
}
