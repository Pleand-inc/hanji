#![cfg(test)]

use hanji_engine::terminal::Terminal;

use crate::history::history_of;
use crate::reading::{
    after, cursor_of, ends_softly, margins_of, numbered_rows, numbers, rows_in, rows_of, to,
};

const MARGINS_5_AND_10: &str = "\x1B[5;10r";

fn numbered_with_margins(then: &str) -> Terminal {
    after(
        (80, 24),
        &format!("{}{MARGINS_5_AND_10}{then}", numbered_rows(24)),
    )
}

fn shows_in_the_region(terminal: &Terminal, region: [&str; 6]) {
    assert_eq!(rows_in(terminal, 1, 4), numbers(1, 4));
    assert_eq!(rows_in(terminal, 5, 10), region);
    assert_eq!(rows_in(terminal, 11, 24), numbers(11, 24));
}

#[test]
fn setting_margins_moves_the_cursor_to_the_first_place() {
    let terminal = after((80, 24), "\x1B[12;7H\x1B[5;10r");
    assert_eq!(margins_of(&terminal), (5, 10));
    assert_eq!(cursor_of(&terminal), (1, 1));
}

#[test]
fn a_line_feed_at_the_bottom_margin_moves_the_region_up() {
    let terminal = numbered_with_margins("\x1B[10;1H\n");
    shows_in_the_region(&terminal, ["6", "7", "8", "9", "10", ""]);
    assert_eq!(cursor_of(&terminal), (10, 1));
}

#[test]
fn a_step_up_at_the_top_margin_moves_the_region_down() {
    let terminal = numbered_with_margins("\x1B[5;1H\x1BM");
    shows_in_the_region(&terminal, ["", "5", "6", "7", "8", "9"]);
    assert_eq!(cursor_of(&terminal), (5, 1));
}

#[test]
fn margins_whose_top_is_not_above_the_bottom_have_no_effect() {
    for faulty in ["\x1B[10;5r", "\x1B[5;5r"] {
        let terminal = after((80, 24), &format!("{MARGINS_5_AND_10}\x1B[3;3H{faulty}"));
        assert_eq!(margins_of(&terminal), (5, 10), "{faulty:?}");
        assert_eq!(cursor_of(&terminal), (3, 3), "{faulty:?}");
    }
}

#[test]
fn a_margin_that_is_left_out_is_the_first_or_the_last_row() {
    let taken_away = format!("{MARGINS_5_AND_10}\x1B[3;3H\x1B[r");
    let terminal = after((80, 24), &taken_away);
    assert_eq!(margins_of(&terminal), (1, 24));
    assert_eq!(cursor_of(&terminal), (1, 1));
    let below = after((80, 24), &format!("{taken_away}\x1B[5;99r"));
    assert_eq!(margins_of(&below), (5, 24));
}

#[test]
fn a_step_at_the_edge_of_the_screen_outside_the_margins_moves_no_row() {
    let text = format!("{}\x1B[2;19r", numbered_rows(24));
    let below = after((80, 24), &format!("{text}\x1B[24;1H\n"));
    assert_eq!(rows_of(&below), numbers(1, 24));
    assert_eq!(cursor_of(&below), (24, 1));
    let above = after((80, 24), &format!("{text}\x1B[1;1H\x1BM"));
    assert_eq!(rows_of(&above), numbers(1, 24));
    assert_eq!(cursor_of(&above), (1, 1));
}

#[test]
fn a_wrap_in_the_last_row_below_the_margins_stays_in_that_row() {
    let terminal = after((3, 4), "\x1B[1;2r\x1B[4;1Habcd");
    assert_eq!(rows_of(&terminal), ["", "", "", "dbc"]);
    assert_eq!(cursor_of(&terminal), (4, 2));
}

#[test]
fn a_movement_by_a_count_that_begins_between_the_margins_stops_at_them() {
    for (movement, row) in [
        ("\x1B[99A", 5),
        ("\x1B[99F", 5),
        ("\x1B[99B", 10),
        ("\x1B[99E", 10),
    ] {
        let terminal = after((80, 24), &format!("{MARGINS_5_AND_10}\x1B[8;1H{movement}"));
        assert_eq!(cursor_of(&terminal), (row, 1), "{movement:?}");
    }
}

#[test]
fn a_movement_by_a_count_that_begins_outside_stops_at_the_next_margin_or_edge() {
    for (from, movement, row) in [
        (3, "\x1B[99A", 1),
        (12, "\x1B[99A", 5),
        (3, "\x1B[99B", 10),
        (12, "\x1B[99B", 24),
    ] {
        let text = format!("{MARGINS_5_AND_10}{}{movement}", to(from, 1));
        assert_eq!(
            cursor_of(&after((80, 24), &text)),
            (row, 1),
            "{movement:?} from {from}"
        );
    }
}

#[test]
fn places_count_from_the_margins_while_the_mode_is_set() {
    for (place, row) in [
        ("\x1B[1;1H", 5),
        ("\x1B[2;1H", 6),
        ("\x1B[99;1H", 10),
        ("\x1B[99B", 10),
        ("\x1B[99B\x1B[99A", 5),
        ("\x1B[99d", 10),
    ] {
        let terminal = after((80, 24), &format!("{MARGINS_5_AND_10}\x1B[?6h{place}"));
        assert_eq!(cursor_of(&terminal), (row, 1), "{place:?}");
    }
}

#[test]
fn setting_the_mode_and_taking_it_away_move_the_cursor_to_the_first_place() {
    let set = format!("{MARGINS_5_AND_10}\x1B[7;3H\x1B[?6h");
    assert_eq!(cursor_of(&after((80, 24), &set)), (5, 1));
    let taken_away = after((80, 24), &format!("{set}\x1B[3;3H\x1B[?6l"));
    assert_eq!(cursor_of(&taken_away), (1, 1));
}

#[test]
fn a_restored_cursor_stays_between_margins_from_which_places_count() {
    let terminal = after((80, 24), "\x1B[?6h\x1B[20;4H\x1B7\x1B[5;10r\x1B8");
    assert_eq!(cursor_of(&terminal), (10, 4));
}

#[test]
fn rows_are_inserted_between_the_margins() {
    let terminal = numbered_with_margins("\x1B[6;2H\x1B[2L");
    shows_in_the_region(&terminal, ["5", "", "", "6", "7", "8"]);
    assert_eq!(cursor_of(&terminal), (6, 1));
}

#[test]
fn rows_are_deleted_between_the_margins() {
    let terminal = numbered_with_margins("\x1B[6;2H\x1B[2M");
    shows_in_the_region(&terminal, ["5", "8", "9", "10", "", ""]);
    assert_eq!(cursor_of(&terminal), (6, 1));
}

#[test]
fn rows_are_not_inserted_or_deleted_outside_the_margins() {
    for change in ["\x1B[2M", "\x1B[2L"] {
        for row in [4, 11, 12] {
            let terminal = numbered_with_margins(&format!("{}{change}", to(row, 3)));
            assert_eq!(rows_of(&terminal), numbers(1, 24), "{change:?} in {row}");
            assert_eq!(cursor_of(&terminal), (row, 3), "{change:?} in {row}");
        }
    }
}

#[test]
fn rows_that_are_deleted_at_the_top_of_the_screen_are_gone() {
    let terminal = after((80, 24), &format!("{}\x1B[H\x1B[2M", numbered_rows(24)));
    assert_eq!(rows_in(&terminal, 1, 22), numbers(3, 24));
    assert_eq!(rows_in(&terminal, 23, 24), ["", ""]);
    assert_eq!(terminal.count_of_rows_of_the_history(), 0);
}

#[test]
fn a_scroll_by_a_count_gives_rows_to_the_history_only_upward_and_from_row_1() {
    for (scroll, rows_that_left) in [
        ("\x1B[5;10r\x1B[2S", vec![]),
        ("\x1B[2T", vec![]),
        ("\x1B[1;10r\x1B[2S", numbers(1, 2)),
    ] {
        let terminal = after((80, 24), &format!("{}{scroll}", numbered_rows(24)));
        assert_eq!(history_of(&terminal), rows_that_left, "{scroll:?}");
    }
}

#[test]
fn the_region_is_moved_up_by_a_count() {
    let terminal = numbered_with_margins("\x1B[2S");
    shows_in_the_region(&terminal, ["7", "8", "9", "10", "", ""]);
}

#[test]
fn the_region_is_moved_down_by_a_count() {
    let terminal = numbered_with_margins("\x1B[2T");
    shows_in_the_region(&terminal, ["", "", "5", "6", "7", "8"]);
}

#[test]
fn the_cursor_stays_while_the_region_is_moved_by_a_count() {
    for scroll in ["\x1B[2S", "\x1B[2T"] {
        let terminal = after((80, 24), &format!("{MARGINS_5_AND_10}\x1B[8;4H{scroll}"));
        assert_eq!(cursor_of(&terminal), (8, 4), "{scroll:?}");
    }
}

#[test]
fn text_that_wraps_at_the_bottom_margin_moves_the_region_up() {
    let terminal = after((3, 4), "1\x1B[2;3r\x1B[4;1H4\x1B[2;1Habcdefgh");
    assert_eq!(rows_of(&terminal), ["1", "def", "gh", "4"]);
    assert!(ends_softly(&terminal, 2));
    assert!(!ends_softly(&terminal, 1));
    assert!(!ends_softly(&terminal, 3));
}
