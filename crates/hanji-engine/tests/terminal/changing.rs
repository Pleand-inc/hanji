#![cfg(test)]

use hanji_engine::terminal::{Color, Kind, Look, Place};

use crate::reading::{after, cursor_of, full_of_letters, look_at, row_of, rows_in, rows_of, to};

const BLUE: Color = Color::OfThePalette(4);

fn blue_background() -> Look {
    let mut look = Look::default();
    look.background = BLUE;
    look
}

#[test]
fn each_form_of_erasing_empties_its_cells_and_leaves_the_cursor() {
    for (erasure, rows) in [
        ("\x1B[J", ["xxxxx", "xx", ""]),
        ("\x1B[1J", ["", "...xx", "xxxxx"]),
        ("\x1B[2J", ["", "", ""]),
        ("\x1B[K", ["xxxxx", "xx", "xxxxx"]),
        ("\x1B[1K", ["xxxxx", "...xx", "xxxxx"]),
        ("\x1B[2K", ["xxxxx", "", "xxxxx"]),
        ("\x1B[2X", ["xxxxx", "xx..x", "xxxxx"]),
    ] {
        let text = format!("{}{}{erasure}", full_of_letters(5, 3), to(2, 3));
        let terminal = after((5, 3), &text);
        assert_eq!(rows_of(&terminal), rows, "{erasure:?}");
        assert_eq!(cursor_of(&terminal), (2, 3), "{erasure:?}");
    }
}

#[test]
fn the_whole_screen_is_erased_from_one_of_its_ends() {
    let full = full_of_letters(80, 24);
    for erasure in ["\x1B[H\x1B[J", "\x1B[24;80H\x1B[1J"] {
        let terminal = after((80, 24), &format!("{full}{erasure}"));
        assert_eq!(rows_of(&terminal), vec![""; 24], "{erasure:?}");
        assert_eq!(terminal.count_of_rows_of_the_history(), 0, "{erasure:?}");
    }
}

#[test]
fn a_count_of_erased_cells_stops_at_the_end_of_the_row() {
    let text = format!("{}{}\x1B[100X", full_of_letters(80, 3), to(2, 71));
    let full = "x".repeat(80);
    assert_eq!(
        rows_of(&after((80, 3), &text)),
        [full.clone(), "x".repeat(70), full]
    );
}

#[test]
fn emptied_cells_take_the_background_of_the_moment_and_no_other_part_of_the_look() {
    for (change, row, column) in [
        ("\x1B[K", 2, 5),
        ("\x1B[S", 3, 1),
        ("\x1B[T", 1, 1),
        ("\x1B[L", 2, 1),
        ("\x1B[M", 3, 1),
        ("\x1B[P", 2, 5),
        ("\x1B[@", 2, 3),
    ] {
        let text = format!("{}{}\x1B[31;44;4m{change}", full_of_letters(5, 3), to(2, 3));
        let terminal = after((5, 3), &text);
        let place = Place {
            row: row - 1,
            column: column - 1,
        };
        let cell = terminal.cell(place).unwrap();
        assert_eq!(cell.kind, Kind::Empty, "{change:?}");
        assert_eq!(cell.look, blue_background(), "{change:?}");
    }
}

#[test]
fn a_letter_that_an_erasure_leaves_keeps_its_look() {
    let terminal = after((5, 1), "ab\x1B[44m\x1B[K");
    assert_eq!(look_at(&terminal, 1, 2), Look::default());
    assert_eq!(look_at(&terminal, 1, 3), blue_background());
}

#[test]
fn cells_are_inserted_and_those_past_the_edge_are_gone() {
    let terminal = after((10, 2), "abcdefghij\x1B[1;2H\x1B[2@");
    assert_eq!(rows_of(&terminal), ["a..bcdefgh", ""]);
    assert_eq!(cursor_of(&terminal), (1, 2));
}

#[test]
fn cells_are_deleted() {
    let terminal = after((10, 2), "abcdef\x1B[1;2H\x1B[2P");
    assert_eq!(rows_of(&terminal), ["adef", ""]);
    assert_eq!(cursor_of(&terminal), (1, 2));
}

#[test]
fn text_follows_where_cells_were_inserted_or_deleted() {
    let row = "abcdef\x1B[1;2H";
    assert_eq!(
        row_of(&after((10, 2), &format!("{row}\x1B[2@x")), 1),
        "ax.bcdef"
    );
    assert_eq!(
        row_of(&after((10, 2), &format!("{row}\x1B[2Px")), 1),
        "axef"
    );
}

#[test]
fn each_character_is_inserted_while_the_mode_is_set() {
    assert_eq!(row_of(&after((10, 2), "abc\x1B[2G\x1B[4hX"), 1), "aXbc");
    assert_eq!(
        row_of(&after((10, 2), "abc\x1B[2G\x1B[4h\x1B[4lX"), 1),
        "aXc"
    );
}

#[test]
fn a_character_that_is_inserted_into_a_full_row_pushes_the_last_one_out() {
    let terminal = after((10, 2), "abcdefghij\r\nnext\x1B[1;2H\x1B[4hX");
    assert_eq!(rows_of(&terminal), ["aXbcdefghi", "next"]);
}

#[test]
fn a_letter_over_one_half_of_a_character_of_two_cells_empties_the_other() {
    assert_eq!(row_of(&after((10, 2), "가b\x1B[2Gx"), 1), ".xb");
    assert_eq!(row_of(&after((10, 2), "가b\x1B[1Gx"), 1), "x.b");
}

#[test]
fn a_character_of_two_cells_over_two_halves_empties_the_halves_beside_it() {
    assert_eq!(row_of(&after((10, 2), "가나b\x1B[2G다"), 1), ".다.b");
}

#[test]
fn a_character_of_two_cells_that_is_pushed_over_the_edge_is_gone() {
    let terminal = after((10, 2), "\x1B[9G가\x1B[1G\x1B[@");
    assert_eq!(rows_of(&terminal), ["", ""]);
}

#[test]
fn a_change_at_the_second_half_of_a_character_of_two_cells_empties_both() {
    for (change, row) in [("\x1B[X", "..b"), ("\x1B[@", "...b"), ("\x1B[P", ".b")] {
        let terminal = after((10, 2), &format!("가b\x1B[2G{change}"));
        assert_eq!(row_of(&terminal, 1), row, "{change:?}");
    }
}

#[test]
fn a_change_at_the_first_half_of_a_character_of_two_cells_leaves_no_part_of_it() {
    for (change, row) in [("\x1B[X", "..b"), ("\x1B[P", ".b")] {
        let terminal = after((10, 2), &format!("가b\x1B[1G{change}"));
        assert_eq!(row_of(&terminal, 1), row, "{change:?}");
    }
}

#[test]
fn a_character_of_two_cells_moves_as_a_whole_when_a_cell_is_inserted_before_it() {
    let terminal = after((10, 2), "a가b\x1B[1G\x1B[@");
    assert_eq!(row_of(&terminal, 1), ".a가b");
    assert_eq!(rows_in(&terminal, 2, 2), [""]);
}
