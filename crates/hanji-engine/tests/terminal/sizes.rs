#![cfg(test)]

use hanji_engine::terminal::{Failure, Size, Terminal};

use crate::history::history_of;
use crate::reading::{
    after, cursor_of, full_of_letters, margins_of, numbered_rows, numbers, row_of, rows_in,
    rows_of, terminal_of, to,
};

fn size(columns: u16, rows: u16) -> Size {
    Size { columns, rows }
}

#[test]
fn a_terminal_of_the_smallest_size_shows_the_last_character_of_two_cells() {
    let terminal = after((2, 1), "가나");
    assert_eq!(rows_of(&terminal), ["나"]);
    assert_eq!(history_of(&terminal), ["가"]);
    assert!(terminal.last_row_of_the_history_goes_on());
}

#[test]
fn a_row_that_wraps_out_of_a_terminal_of_one_row_goes_on_in_the_screen() {
    let terminal = after((2, 1), "abc");
    assert_eq!(rows_of(&terminal), ["c"]);
    assert!(terminal.last_row_of_the_history_goes_on());
}

#[test]
fn a_change_outside_the_range_is_refused_and_the_terminal_stays_as_it_was() {
    let mut terminal = after((80, 24), "text\x1B[5;10r");
    for refused in [size(1, 24), size(1_001, 24), size(80, 501), size(80, 0)] {
        assert_eq!(
            terminal.change_the_size(refused),
            Err(Failure::SizeRefused),
            "{refused:?}"
        );
    }
    assert_eq!(terminal.size(), size(80, 24));
    assert_eq!(row_of(&terminal, 1), "text");
    assert_eq!(margins_of(&terminal), (5, 10));
}

#[test]
fn a_new_terminal_outside_the_range_is_refused() {
    for refused in [size(1_001, 24), size(80, 501), size(1, 24), size(80, 0)] {
        assert_eq!(
            Terminal::new(refused).unwrap_err(),
            Failure::SizeRefused,
            "{refused:?}"
        );
    }
}

#[test]
fn a_refusal_is_told_by_its_name() {
    assert_eq!(Failure::SizeRefused.to_string(), "size-refused");
}

#[test]
fn a_terminal_of_the_largest_size_is_made() {
    assert_eq!(terminal_of(1_000, 500).size(), size(1_000, 500));
}

#[test]
fn a_change_inside_the_range_gives_the_size_that_was_asked_for() {
    let mut terminal = terminal_of(80, 24);
    for asked in [size(1_000, 500), size(2, 1)] {
        terminal.change_the_size(asked).unwrap();
        assert_eq!(terminal.size(), asked);
        assert_eq!(rows_of(&terminal).len(), usize::from(asked.rows));
        assert_eq!(
            terminal.row(0).unwrap().cells().len(),
            usize::from(asked.columns)
        );
    }
}

#[test]
fn a_change_of_the_size_takes_the_margins_away() {
    let mut terminal = after((80, 40), "\x1B[1;35r");
    terminal.change_the_size(size(80, 28)).unwrap();
    assert_eq!(margins_of(&terminal), (1, 28));
    terminal.change_the_size(size(80, 60)).unwrap();
    assert_eq!(margins_of(&terminal), (1, 60));
}

#[test]
fn a_tab_stop_stands_at_every_eighth_of_the_columns_that_are_added() {
    let mut terminal = after((80, 24), "\x1B[3g");
    terminal.change_the_size(size(120, 24)).unwrap();
    terminal.take(b"\t");
    assert_eq!(cursor_of(&terminal), (1, 81));
    terminal.take(b"\t");
    assert_eq!(cursor_of(&terminal), (1, 89));
}

#[test]
fn a_saved_column_that_is_no_longer_there_becomes_the_last() {
    let mut terminal = after((100, 24), "\x1B[3;100H\x1B7");
    terminal.change_the_size(size(80, 24)).unwrap();
    terminal.take(b"\x1B[H\x1B8");
    assert_eq!(cursor_of(&terminal), (3, 80));
}

fn place_restored_after(text: &str, changed: Size) -> ((u16, u16), bool) {
    let mut terminal = after((10, 3), &format!("{text}\x1B7\x1B[H"));
    terminal.change_the_size(changed).unwrap();
    terminal.take(b"\x1B8");
    (cursor_of(&terminal), terminal.is_a_wrap_pending())
}

#[test]
fn a_saved_cursor_stays_on_its_character() {
    let on_the_h = "abcdefghij\x1B[1;8H";
    assert_eq!(place_restored_after(on_the_h, size(5, 3)), ((2, 3), false));
    let in_the_second_line = "abcdefghij\r\nk\x1B[2;1H";
    assert_eq!(
        place_restored_after(in_the_second_line, size(5, 4)),
        ((3, 1), false)
    );
}

#[test]
fn a_saved_cursor_stays_on_an_empty_cell_between_the_text_of_its_line() {
    let on_an_empty_cell = "a\x1B[1;10Hb\x1B[1;8H";
    assert_eq!(
        place_restored_after(on_an_empty_cell, size(5, 3)),
        ((2, 3), false)
    );
}

#[test]
fn a_saved_cursor_behind_the_text_stays_in_the_row_of_the_text() {
    for (columns, column) in [(9, 8), (5, 5)] {
        assert_eq!(
            place_restored_after("ab\x1B[1;8H", size(columns, 3)),
            ((1, column), false),
            "{columns}"
        );
    }
}

#[test]
fn a_saved_cursor_with_a_pending_wrap_stays_behind_its_character() {
    assert_eq!(
        place_restored_after("abcdefghij", size(5, 3)),
        ((2, 5), true)
    );
    assert_eq!(
        place_restored_after("abcdefghij", size(20, 3)),
        ((1, 11), false)
    );
}

type RestoredPlace = ((u16, u16), bool);

fn assert_that_it_is_restored_to(cases: &[((u16, u16), &str, Size, RestoredPlace)]) {
    for (from, text, changed, expected) in cases {
        let mut terminal = after(*from, text);
        terminal.change_the_size(*changed).unwrap();
        terminal.take(b"\x1B8");
        let restored = (cursor_of(&terminal), terminal.is_a_wrap_pending());
        assert_eq!(restored, *expected, "{text:?} {changed:?}");
    }
}

#[test]
fn a_saved_cursor_with_a_pending_wrap_on_an_empty_cell_goes_behind_that_cell() {
    assert_that_it_is_restored_to(&[
        (
            (2, 3),
            "xx\x1B7\r\x1B[K\x1B[2G한",
            size(3, 3),
            ((1, 3), false),
        ),
        (
            (3, 3),
            "xyz\x1B7\r\x1B[Kab\x1B[3G한",
            size(2, 3),
            ((2, 2), false),
        ),
        (
            (3, 3),
            "abcxyz\x1B7\rab\x1B[X한",
            size(6, 3),
            ((1, 6), true),
        ),
    ]);
}

#[test]
fn a_saved_cursor_behind_the_text_goes_to_the_last_column_of_the_row_on_which_its_own_goes_on() {
    let in_the_last_row = "x한\x1B7xx한";
    let below_two_empty_rows = format!("\r\n\r\n{in_the_last_row}");
    assert_that_it_is_restored_to(&[
        ((3, 3), "abcdef\x1B7\x1B[X", size(4, 3), ((1, 4), true)),
        ((3, 3), &below_two_empty_rows, size(6, 3), ((2, 6), true)),
        ((3, 1), in_the_last_row, size(6, 1), ((1, 1), false)),
    ]);
}

#[test]
fn a_saved_cursor_whose_row_left_the_screen_is_restored_to_the_first_place() {
    for screen in ["", "\x1B[?1049h"] {
        let mut terminal = after((5, 3), &format!("{screen}one\x1B7\r\ntwo\r\nend"));
        terminal.change_the_size(size(5, 2)).unwrap();
        terminal.take(b"\x1B8");
        assert_eq!(cursor_of(&terminal), (1, 1), "{screen:?}");
    }
}

#[test]
fn a_cursor_with_a_pending_wrap_on_the_alternate_screen_stays_behind_its_character() {
    for (columns, column, is_pending) in [(12, 11, false), (5, 5, true)] {
        let mut terminal = after((10, 3), "\x1B[?1049habcdefghij");
        terminal.change_the_size(size(columns, 3)).unwrap();
        assert_eq!(cursor_of(&terminal), (1, column), "{columns}");
        assert_eq!(terminal.is_a_wrap_pending(), is_pending, "{columns}");
    }
}

#[test]
fn a_cursor_that_was_never_saved_is_restored_to_the_first_place_after_a_change_of_the_size() {
    for changed in [size(8, 3), size(2, 1)] {
        let mut terminal = after((2, 2), "abcdefg\x1B[1;1H");
        terminal.change_the_size(changed).unwrap();
        terminal.take(b"\x1B[2;2H\x1B8");
        assert_eq!(cursor_of(&terminal), (1, 1), "{changed:?}");
    }
}

#[test]
fn a_saved_cursor_behind_the_text_counts_its_column_from_the_cell_where_its_row_goes_on() {
    assert_that_it_is_restored_to(&[(
        (3, 3),
        "abcdef\x1B[2;3H\x1B7\x1B[X",
        size(8, 3),
        ((1, 6), false),
    )]);
}

#[test]
fn a_cursor_that_was_saved_in_the_first_place_stays_on_its_character() {
    assert_that_it_is_restored_to(&[(
        (2, 2),
        "abcdefg\x1B[1;1H\x1B7\x1B[2;2H",
        size(8, 3),
        ((1, 5), false),
    )]);
}

#[test]
fn the_cursor_that_the_alternate_screen_saved_in_the_first_place_stays_on_its_character() {
    let mut terminal = after((2, 2), "abcdefg\x1B[1;1H\x1B[?1049h");
    terminal.change_the_size(size(8, 3)).unwrap();
    terminal.take(b"\x1B[?1049l");
    assert_eq!(rows_of(&terminal), ["abcdefg", "", ""]);
    assert_eq!(cursor_of(&terminal), (1, 5));
}

#[test]
fn a_cursor_behind_the_text_that_the_alternate_screen_saved_stays_at_its_cell_of_the_line() {
    let without_a_pending_wrap = "abcdef\x1B[2;3H\x1B[X\x1B[?1049h";
    let with_a_pending_wrap = "abcdef\x1B7\x1B[X\x1B8\x1B[?1049h";
    for (text, columns, expected) in [
        (without_a_pending_wrap, 4, ((2, 2), false)),
        (without_a_pending_wrap, 2, ((3, 2), false)),
        (with_a_pending_wrap, 4, ((2, 3), false)),
        (with_a_pending_wrap, 2, ((3, 2), true)),
    ] {
        let mut terminal = after((3, 3), text);
        terminal.change_the_size(size(columns, 3)).unwrap();
        terminal.take(b"\x1B[?1049l");
        let restored = (cursor_of(&terminal), terminal.is_a_wrap_pending());
        assert_eq!(restored, expected, "{text:?} {columns}");
    }
}

#[test]
fn a_character_of_two_cells_that_the_new_edge_cuts_is_gone() {
    let mut terminal = after((10, 2), "\x1B[?1049h12345678가");
    terminal.change_the_size(size(9, 2)).unwrap();
    assert_eq!(rows_of(&terminal), ["12345678", ""]);
}

#[test]
fn rows_of_the_alternate_screen_are_cut_or_get_empty_cells_when_the_columns_change() {
    let mut terminal = after((10, 2), "\x1B[?1049h0123456789next");
    terminal.change_the_size(size(8, 2)).unwrap();
    assert_eq!(rows_of(&terminal), ["01234567", "next"]);
    terminal.change_the_size(size(10, 2)).unwrap();
    assert_eq!(rows_of(&terminal), ["01234567", "next"]);
    assert_eq!(terminal.row(0).unwrap().cells().len(), 10);
}

#[test]
fn a_full_alternate_screen_that_gets_fewer_rows_keeps_its_last_ones() {
    let mut terminal = after((80, 40), &format!("\x1B[?1049h{}", numbered_rows(40)));
    terminal.change_the_size(size(80, 28)).unwrap();
    assert_eq!(rows_of(&terminal), numbers(13, 40));
    assert_eq!(cursor_of(&terminal), (28, 3));
    terminal.change_the_size(size(80, 40)).unwrap();
    assert_eq!(rows_in(&terminal, 1, 28), numbers(13, 40));
    assert_eq!(rows_in(&terminal, 29, 40), vec![""; 12]);
}

#[test]
fn empty_rows_of_the_alternate_screen_go_before_rows_of_text() {
    let text = format!("\x1B[?1049h{}{}", numbered_rows(10), to(10, 7));
    let mut terminal = after((80, 40), &text);
    terminal.change_the_size(size(80, 28)).unwrap();
    assert_eq!(rows_in(&terminal, 1, 10), numbers(1, 10));
    terminal.change_the_size(size(80, 5)).unwrap();
    assert_eq!(rows_of(&terminal), numbers(6, 10));
    assert_eq!(cursor_of(&terminal), (5, 7));
}

#[test]
fn a_row_whose_text_stands_in_the_columns_that_go_counts_as_empty_on_the_alternate_screen() {
    for text_that_goes in ["x", "\x08한"] {
        let text = format!("\x1B[?1049hxx\x1B[2;3H{text_that_goes}\x1B[H");
        let mut terminal = after((4, 2), &text);
        terminal.change_the_size(size(2, 1)).unwrap();
        assert_eq!(rows_of(&terminal), ["xx"], "{text_that_goes:?}");
    }
}

#[test]
fn a_cursor_whose_row_left_the_alternate_screen_goes_to_row_1_and_keeps_its_column() {
    let text = format!("\x1B[?1049h{}{}", full_of_letters(80, 40), to(5, 7));
    let mut terminal = after((80, 40), &text);
    terminal.change_the_size(size(80, 28)).unwrap();
    assert_eq!(cursor_of(&terminal), (1, 7));
}

#[test]
fn a_wrap_stays_pending_when_the_rows_change_and_not_when_the_columns_do() {
    let mut terminal = after((10, 4), "abcdefghij");
    terminal.change_the_size(size(10, 6)).unwrap();
    assert!(terminal.is_a_wrap_pending());
    terminal.change_the_size(size(12, 6)).unwrap();
    assert!(!terminal.is_a_wrap_pending());
}
