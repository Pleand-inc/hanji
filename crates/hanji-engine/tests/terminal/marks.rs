#![cfg(test)]

use hanji_engine::terminal::{Color, Kind, Place, Terminal};

use crate::history::{change, every_line_of, history_of, numbered_lines};
use crate::reading::{after, cursor_of, ends_softly, numbers, row_of, rows_in, rows_of};

fn mark(parts: &str) -> String {
    format!("\x1B]133;{parts}\x1B\\")
}

fn letters(count: usize) -> String {
    "x".repeat(count)
}

#[test]
fn a_mark_counts_with_parts_that_the_engine_does_not_know() {
    let text = format!(
        "{}\x1B[>1uabc{}{}$",
        mark("C;cmdline=x"),
        mark("D;0;aid=12"),
        mark("A;cl=m;aid=12")
    );
    let terminal = after((80, 24), &text);
    assert_eq!(terminal.keyboard_flags(), 0);
    assert_eq!(rows_in(&terminal, 1, 2), ["abc", "$"]);
}

#[test]
fn a_further_row_of_a_prompt_is_cleared_with_the_row_that_the_prompt_began_in() {
    let text = format!(
        "{}\r\n{}first\r\n{}second",
        numbered_lines(4),
        mark("A"),
        mark("A;k=s")
    );
    let mut terminal = after((80, 24), &text);
    assert_eq!(rows_in(&terminal, 5, 6), ["first", "second"]);
    change(&mut terminal, 60, 24);
    assert_eq!(rows_in(&terminal, 1, 6), ["1", "2", "3", "4", "", ""]);
}

#[test]
fn a_marked_prompt_begins_in_the_next_row_when_the_output_has_no_line_feed_at_its_end() {
    let terminal = after((80, 24), &format!("abc{}$", mark("A")));
    assert_eq!(rows_in(&terminal, 1, 2), ["abc", "$"]);
}

#[test]
fn a_marked_prompt_stays_in_its_row_when_the_cursor_is_in_column_1() {
    let terminal = after((80, 24), &format!("abc\r\n{}$", mark("A")));
    assert_eq!(rows_in(&terminal, 1, 3), ["abc", "$", ""]);
}

#[test]
fn a_row_that_went_on_into_the_row_of_a_marked_prompt_ends_hard() {
    let terminal = after((10, 24), &format!("abcdefghijk\r{}$", mark("A")));
    assert_eq!(rows_in(&terminal, 1, 3), ["abcdefghij", "$", ""]);
    assert!(!ends_softly(&terminal, 1));
}

#[test]
fn a_prompt_without_a_mark_goes_on_where_the_output_ended() {
    assert_eq!(row_of(&after((80, 24), "abc$"), 1), "abc$");
}

#[test]
fn a_marked_prompt_is_emptied_when_the_columns_change() {
    let text = format!("output\r\n{}{}", mark("A"), letters(90));
    let mut terminal = after((100, 4), &text);
    change(&mut terminal, 60, 4);
    assert_eq!(rows_of(&terminal), ["output", "", "", ""]);
}

#[test]
fn a_marked_prompt_keeps_its_rows_and_the_cursor_its_row_when_the_columns_change() {
    for (count, column, column_at_60) in [(190, 91, 60), (130, 31, 31)] {
        let text = format!("output\r\n{}{}", mark("A"), letters(count));
        let mut terminal = after((100, 4), &text);
        assert_eq!(cursor_of(&terminal), (3, column), "{count}");
        change(&mut terminal, 60, 4);
        assert_eq!(rows_of(&terminal), ["output", "", "", ""], "{count}");
        assert_eq!(cursor_of(&terminal), (3, column_at_60), "{count}");
    }
}

#[test]
fn a_cursor_saved_in_a_marked_prompt_keeps_its_row_and_its_column_when_the_columns_change() {
    for (columns, column) in [(8, 5), (4, 4)] {
        let text = format!("out\r\n{}{}\x1B7\x1B[H", mark("A"), letters(14));
        let mut terminal = after((10, 4), &text);
        change(&mut terminal, columns, 4);
        terminal.take(b"\x1B8");
        assert_eq!(rows_of(&terminal), ["out", "", "", ""], "{columns}");
        assert_eq!(cursor_of(&terminal), (3, column), "{columns}");
    }
}

#[test]
fn a_cursor_saved_with_a_pending_wrap_goes_behind_its_emptied_cell_of_a_marked_prompt() {
    let on_the_screen = format!("{}{}\x1B7", mark("A"), letters(5));
    let with_a_row_in_the_history = format!("{}{}\x1B7xxx", mark("A"), letters(10));
    for (text, row) in [(on_the_screen, 1), (with_a_row_in_the_history, 3)] {
        for (columns, column, is_pending) in [(7, 6, false), (3, 3, true)] {
            let mut terminal = after((5, 2), &text);
            change(&mut terminal, columns, 4);
            terminal.take(b"\x1B8");
            assert_eq!(cursor_of(&terminal), (row, column), "{text:?} {columns}");
            assert_eq!(terminal.is_a_wrap_pending(), is_pending, "{text:?}");
        }
    }
}

#[test]
fn a_marked_prompt_is_found_again_after_its_row_moved() {
    let mut terminal = after(
        (80, 24),
        &format!("{}\r\n{}$", numbered_lines(30), mark("A")),
    );
    terminal.take(b"\r\nx");
    change(&mut terminal, 80, 10);
    assert_eq!(rows_in(&terminal, 8, 10), ["30", "$", "x"]);
    change(&mut terminal, 60, 10);
    assert_eq!(rows_in(&terminal, 1, 8), numbers(23, 30));
    assert_eq!(rows_in(&terminal, 9, 10), ["", ""]);
    assert_eq!(history_of(&terminal), numbers(1, 22));
}

#[test]
fn the_rows_of_a_marked_prompt_that_are_in_the_history_are_emptied_when_the_columns_change() {
    let prompt = format!("{}{}", mark("A"), letters(13));
    for before_it in ["", "output\r\n"] {
        let mut terminal = after((5, 2), &format!("{before_it}{prompt}"));
        change(&mut terminal, 7, 4);
        let lines = every_line_of(&terminal);
        assert_eq!(lines.concat(), before_it.trim_end(), "{before_it:?}");
    }
}

fn prompt_in_the_history_whose_first_row_holds_a_line(size: (u16, u16), text: &str) -> Terminal {
    let terminal = after(size, &format!("x{}\x1B[H{text}", mark("A")));
    assert_eq!(terminal.rows_of_the_prompt_in_the_history(), 1);
    terminal
}

#[test]
fn a_line_that_goes_on_into_a_marked_prompt_in_the_history_keeps_its_rows_above_the_prompt() {
    for (columns, rows) in [(7, 4), (7, 1), (4, 2), (3, 2), (2, 6)] {
        let text = "abcdefghijklmnopqr";
        let mut terminal = prompt_in_the_history_whose_first_row_holds_a_line((5, 2), text);
        change(&mut terminal, columns, rows);
        assert_eq!(
            every_line_of(&terminal).concat(),
            "abcde",
            "{columns} by {rows}"
        );
    }
}

#[test]
fn the_empty_cell_before_a_wide_character_of_a_marked_prompt_keeps_its_background() {
    let text = "\x1B[44mabcd한한한한한";
    let mut terminal = prompt_in_the_history_whose_first_row_holds_a_line((5, 2), text);
    change(&mut terminal, 7, 4);
    let looks = [3, 4, 5].map(|column| {
        let cell = terminal.cell(Place { row: 0, column }).unwrap();
        (cell.kind, cell.look.background)
    });
    let blue = Color::OfThePalette(4);
    assert_eq!(
        looks,
        [
            (Kind::OneCell, blue),
            (Kind::Empty, blue),
            (Kind::Empty, Color::Default)
        ]
    );
    assert_eq!(rows_of(&terminal), ["abcd", "", "", ""]);
}

#[test]
fn the_empty_cell_that_a_wide_character_left_above_a_marked_prompt_keeps_its_background() {
    for (scroll, columns) in [("", 7), ("", 3), ("\x1B[S", 7), ("\x1B[S", 3)] {
        let text = format!("\r\n{}\x1B[H\x1B[44mabcd한{scroll}", mark("A"));
        let mut terminal = after((5, 3), &text);
        change(&mut terminal, columns, 3);
        let count = terminal.count_of_rows_of_the_history();
        let in_the_history = terminal.rows_of_the_history(0, count).unwrap();
        let on_the_screen = (0..3).map(|row| terminal.row(row).unwrap());
        let blue_cells = in_the_history
            .iter()
            .chain(on_the_screen)
            .flat_map(|row| row.cells().iter())
            .filter(|cell| terminal.look(cell.look()).background == Color::OfThePalette(4))
            .map(|cell| cell.kind())
            .collect::<Vec<_>>();
        assert_eq!(
            blue_cells,
            [
                Kind::OneCell,
                Kind::OneCell,
                Kind::OneCell,
                Kind::OneCell,
                Kind::Empty
            ],
            "{scroll:?} to {columns} columns"
        );
    }
}

#[test]
fn an_empty_cell_that_a_prompt_followed_is_no_longer_of_its_line_when_the_prompt_is_emptied() {
    let text = format!("x\r\n{}\x1B[1;3H\x1B[1m❤\u{FE0F}\x1B[2;1Hx", mark("A"));
    let mut terminal = after((3, 2), &text);
    assert!(ends_softly(&terminal, 1));
    change(&mut terminal, 2, 2);
    assert_eq!(rows_of(&terminal), ["x", ""]);
    assert_eq!(terminal.count_of_rows_of_the_history(), 0);
}

#[test]
fn a_line_that_a_prompt_in_row_1_followed_ends_with_its_text_when_the_prompt_is_emptied() {
    let text = format!("x\r\n{}\x1B[1m\x1B[1;4H한xxx", mark("A"));
    let mut terminal = after((4, 2), &text);
    assert_eq!(history_of(&terminal), ["x"]);
    change(&mut terminal, 2, 3);
    assert_eq!(rows_of(&terminal), ["x", "", ""]);
    assert_eq!(terminal.count_of_rows_of_the_history(), 0);
}

#[test]
fn a_marked_prompt_is_found_in_the_history_after_the_rows_alone_changed() {
    let mut terminal = after((5, 2), &format!("{}{}", mark("A"), letters(13)));
    change(&mut terminal, 5, 1);
    change(&mut terminal, 7, 4);
    assert_eq!(rows_of(&terminal), ["", "", "", ""]);
    assert_eq!(history_of(&terminal), Vec::<String>::new());
}

#[test]
fn a_marked_prompt_is_emptied_after_its_rows_in_the_history_were_cleared() {
    let mut terminal = after((5, 2), &format!("{}{}\x1B[3J", mark("A"), letters(13)));
    change(&mut terminal, 7, 4);
    assert_eq!(rows_of(&terminal), ["", "", "", ""]);
}

#[test]
fn the_prompt_of_a_command_that_runs_stays_when_the_columns_change() {
    let text = format!("{}$ run\r\n{}line", mark("A"), mark("C"));
    let mut terminal = after((100, 24), &text);
    change(&mut terminal, 60, 24);
    assert_eq!(rows_in(&terminal, 1, 2), ["$ run", "line"]);
}

#[test]
fn a_prompt_that_the_shell_does_not_draw_again_stays_when_the_columns_change() {
    let mut terminal = after((100, 24), &format!("{}$ run", mark("A;redraw=0")));
    change(&mut terminal, 60, 24);
    assert_eq!(row_of(&terminal, 1), "$ run");
}

#[test]
fn a_marked_prompt_is_wrapped_again_under_a_full_screen_program() {
    let prompt = format!("{}{}", mark("A"), letters(90));
    let mut terminal = after((100, 24), &format!("output\r\n{prompt}\x1B[?1049h"));
    change(&mut terminal, 60, 24);
    terminal.take(b"\x1B[?1049l");
    assert_eq!(
        rows_in(&terminal, 1, 3),
        ["output", &letters(60), &letters(30)]
    );
}

#[test]
fn a_marked_prompt_that_begins_in_the_history_stays_whole_under_a_full_screen_program() {
    let prompt = "abcdefghijklm";
    let text = format!("{}{prompt}\x1B[?1049h", mark("A"));
    let mut terminal = after((5, 2), &text);
    assert_eq!(history_of(&terminal), ["abcde"]);
    change(&mut terminal, 7, 2);
    terminal.take(b"\x1B[?1049l");
    assert_eq!(every_line_of(&terminal), [prompt]);
}

fn change_under_the_alternate_screen(terminal: &mut Terminal, columns: u16, rows: u16) {
    terminal.take(b"\x1B[?47h");
    change(terminal, columns, rows);
    terminal.take(b"\x1B[?47l");
}

fn lines_that_stay_when_the_prompt_is_emptied(terminal: &mut Terminal) -> Vec<String> {
    let size = terminal.size();
    change(terminal, size.columns + 1, size.rows);
    every_line_of(terminal)
}

#[test]
fn a_marked_prompt_that_was_wrapped_under_the_alternate_screen_is_emptied_from_its_first_row_on() {
    let mut terminal = after((4, 2), &format!("{}abcdefghij", mark("A")));
    change_under_the_alternate_screen(&mut terminal, 3, 2);
    assert_eq!(terminal.rows_of_the_prompt_in_the_history(), 2);
    change(&mut terminal, 5, 2);
    assert_eq!(every_line_of(&terminal).concat(), "");
    change(&mut terminal, 5, 6);
    assert_eq!(rows_of(&terminal), ["", "", "", "", "", ""]);
}

#[test]
fn each_line_of_a_marked_prompt_in_the_history_is_counted_when_it_is_wrapped_again() {
    for (columns, rows) in [(3, 1), (3, 4), (9, 1), (9, 6)] {
        let text = format!("output\r\n{}abcdefg\r\nhijklmn\r\nop", mark("A"));
        let mut terminal = after((5, 1), &text);
        assert_eq!(terminal.rows_of_the_prompt_in_the_history(), 4);
        change_under_the_alternate_screen(&mut terminal, columns, rows);
        assert_eq!(
            lines_that_stay_when_the_prompt_is_emptied(&mut terminal),
            ["output"],
            "{columns} by {rows}"
        );
    }
}

#[test]
fn a_line_above_that_fills_its_rows_stays_when_the_prompt_that_it_goes_on_into_was_wrapped_again() {
    let on_the_screen = (4, "", 0);
    let in_the_history_with_its_line_on_the_screen = (2, "", 1);
    let in_the_history_with_its_line = (3, "\r\n\r\n\r\n", 3);
    for (rows, behind, rows_in_the_history) in [
        on_the_screen,
        in_the_history_with_its_line_on_the_screen,
        in_the_history_with_its_line,
    ] {
        for (first_of_the_prompt, columns) in [("x", 5), ("한", 11)] {
            let prompt = format!("{first_of_the_prompt}{}", letters(20));
            let start = format!("\r\n{}\x1B[Habcdefghij{prompt}{behind}", mark("A"));
            let mut terminal = after((10, rows), &start);
            assert_eq!(
                terminal.rows_of_the_prompt_in_the_history(),
                rows_in_the_history
            );
            change_under_the_alternate_screen(&mut terminal, columns, rows);
            assert_eq!(
                lines_that_stay_when_the_prompt_is_emptied(&mut terminal).concat(),
                "abcdefghij",
                "{rows} rows, {behind:?}, {first_of_the_prompt} at {columns}"
            );
        }
    }
}

#[test]
fn a_marked_prompt_whose_first_cells_were_erased_begins_no_later_than_its_next_line() {
    let text = format!("\r\n{}\x1B[Hoo\x1B[3Cop\r\nsecond", mark("A"));
    let mut terminal = after((6, 4), &text);
    change_under_the_alternate_screen(&mut terminal, 4, 4);
    terminal.take(b"\x1B[2;2H\x1B[K\x1B[4;1H");
    assert_eq!(rows_of(&terminal), ["oo", "", "seco", "nd"]);
    assert!(ends_softly(&terminal, 1));
    change_under_the_alternate_screen(&mut terminal, 2, 6);
    assert_eq!(
        lines_that_stay_when_the_prompt_is_emptied(&mut terminal),
        ["oo"]
    );
}

#[test]
fn a_row_that_the_line_above_shares_with_a_marked_prompt_is_emptied_whole() {
    let start = format!("\r\n{}\x1B[Habcdefghij{}", mark("A"), letters(21));
    let mut terminal = after((10, 4), &start);
    change_under_the_alternate_screen(&mut terminal, 4, 4);
    assert_eq!(
        lines_that_stay_when_the_prompt_is_emptied(&mut terminal).concat(),
        "abcdefgh"
    );
    let mut wrapped_twice = after((10, 4), &start);
    change_under_the_alternate_screen(&mut wrapped_twice, 4, 4);
    change_under_the_alternate_screen(&mut wrapped_twice, 10, 4);
    assert_eq!(
        lines_that_stay_when_the_prompt_is_emptied(&mut wrapped_twice).concat(),
        ""
    );
}

#[test]
fn the_rows_of_a_marked_prompt_below_the_cursor_are_emptied_too() {
    let text = format!("output\r\n{}$ \r\nmenu\x1B[2;3H", mark("A"));
    let mut terminal = after((100, 4), &text);
    change(&mut terminal, 60, 4);
    assert_eq!(rows_of(&terminal), ["output", "", "", ""]);
    assert_eq!(cursor_of(&terminal), (2, 3));
}

#[test]
fn the_rows_of_a_marked_prompt_in_the_history_stay_as_many_as_they_were() {
    let text = format!("output\r\n{}{}", mark("A"), letters(13));
    let mut terminal = after((5, 2), &text);
    assert_eq!(terminal.count_of_rows_of_the_history(), 3);
    change(&mut terminal, 7, 2);
    assert_eq!(history_of(&terminal), ["output", ""]);
    assert_eq!(rows_of(&terminal), ["", ""]);
}

#[test]
fn a_prompt_without_a_mark_is_wrapped_again() {
    let mut terminal = after((100, 24), &format!("output\r\n{}", letters(90)));
    change(&mut terminal, 60, 24);
    assert_eq!(
        rows_in(&terminal, 1, 3),
        ["output", &letters(60), &letters(30)]
    );
}
