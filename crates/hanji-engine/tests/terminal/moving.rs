#![cfg(test)]

use hanji_engine::terminal::{Color, Look};

use crate::reading::{
    after, cursor_of, full_of_letters, look_at, numbered_rows, numbers, row_of, rows_in, rows_of,
    to,
};

#[test]
fn each_movement_inside_the_screen_ends_where_the_table_says() {
    let from_row_10_and_column_10 = [
        ("\x1B[2A", (8, 10)),
        ("\x1B[2B", (12, 10)),
        ("\x1B[2e", (12, 10)),
        ("\x1B[2C", (10, 12)),
        ("\x1B[2a", (10, 12)),
        ("\x1B[2D", (10, 8)),
        ("\x1B[2E", (12, 1)),
        ("\x1B[2F", (8, 1)),
        ("\x1B[5;6H", (5, 6)),
        ("\x1B[5;6f", (5, 6)),
        ("\x1B[5G", (10, 5)),
        ("\x1B[5`", (10, 5)),
        ("\x1B[5d", (5, 10)),
        ("\x08", (10, 9)),
        ("\r", (10, 1)),
        ("\n", (11, 10)),
        ("\x0B", (11, 10)),
        ("\x0C", (11, 10)),
        ("\x1BD", (11, 10)),
        ("\x1BE", (11, 1)),
        ("\x1BM", (9, 10)),
    ];
    for (movement, place) in from_row_10_and_column_10 {
        let terminal = after((80, 24), &format!("{}{movement}", to(10, 10)));
        assert_eq!(cursor_of(&terminal), place, "{movement:?}");
        assert_eq!(rows_of(&terminal), vec![""; 24], "{movement:?}");
    }
}

#[test]
fn a_place_outside_the_screen_is_its_last_one() {
    assert_eq!(cursor_of(&after((80, 24), "\x1B[999;999H")), (24, 80));
}

#[test]
fn a_step_down_in_the_last_row_moves_the_rows_up() {
    for (step, column) in [
        ("\n", 5),
        ("\x0B", 5),
        ("\x0C", 5),
        ("\x1BD", 5),
        ("\x1BE", 1),
    ] {
        let text = format!("{}{}{step}", numbered_rows(24), to(24, 5));
        let terminal = after((80, 24), &text);
        assert_eq!(rows_in(&terminal, 1, 23), numbers(2, 24), "{step:?}");
        assert_eq!(row_of(&terminal, 24), "", "{step:?}");
        assert_eq!(cursor_of(&terminal), (24, column), "{step:?}");
    }
}

#[test]
fn a_step_up_in_the_first_row_moves_the_rows_down() {
    let terminal = after((80, 24), &format!("{}{}\x1BM", numbered_rows(24), to(1, 5)));
    assert_eq!(row_of(&terminal, 1), "");
    assert_eq!(rows_in(&terminal, 2, 24), numbers(1, 23));
    assert_eq!(cursor_of(&terminal), (1, 5));
}

#[test]
fn a_count_past_an_edge_stops_there_and_moves_no_row() {
    let full = format!("{}{}", full_of_letters(80, 24), to(2, 2));
    for (movement, place) in [
        ("\x1B[99A", (1, 2)),
        ("\x1B[99B", (24, 2)),
        ("\x1B[99C", (2, 80)),
        ("\x1B[99D", (2, 1)),
        ("\x1B[99E", (24, 1)),
        ("\x1B[99F", (1, 1)),
        ("\x08\x08", (2, 1)),
    ] {
        let terminal = after((80, 24), &format!("{full}{movement}"));
        assert_eq!(cursor_of(&terminal), place, "{movement:?}");
        assert_eq!(rows_of(&terminal), vec!["x".repeat(80); 24], "{movement:?}");
    }
}

#[test]
fn a_tab_goes_to_the_next_stop() {
    assert_eq!(row_of(&after((80, 24), "ab\tc"), 1), "ab......c");
}

#[test]
fn a_count_of_stops_is_gone_forward_and_back() {
    let forward = "\x1B[2I";
    assert_eq!(cursor_of(&after((80, 24), forward)), (1, 17));
    assert_eq!(
        cursor_of(&after((80, 24), &format!("{forward}\x1B[Z"))),
        (1, 9)
    );
    assert_eq!(
        cursor_of(&after((80, 24), &format!("{forward}\x1B[Z\x1B[2Z"))),
        (1, 1)
    );
}

#[test]
fn a_tab_without_a_stop_to_the_right_goes_to_the_last_column() {
    for tab in ["\t", "\x1B[3I"] {
        let terminal = after((80, 24), &format!("\x1B[75G{tab}"));
        assert_eq!(cursor_of(&terminal), (1, 80), "{tab:?}");
    }
}

#[test]
fn a_program_sets_a_stop_of_its_own_after_it_took_all_away() {
    let one_tab = "\x1B[3g\x1B[5G\x1BH\r\t";
    assert_eq!(cursor_of(&after((80, 24), one_tab)), (1, 5));
    assert_eq!(
        cursor_of(&after((80, 24), &format!("{one_tab}\t"))),
        (1, 80)
    );
}

#[test]
fn the_stop_at_the_cursor_is_taken_away_alone() {
    let terminal = after((80, 24), "\x1B[9G\x1B[g\r\t");
    assert_eq!(cursor_of(&terminal), (1, 17));
}

#[test]
fn each_way_to_save_the_cursor_brings_back_all_that_was_saved() {
    for (save, restore) in [
        ("\x1B7", "\x1B8"),
        ("\x1B[s", "\x1B[u"),
        ("\x1B[?1048h", "\x1B[?1048l"),
    ] {
        let saved = format!("\x1B[2;20r\x1B[?6h\x1B(0\x1B[31m\x1B[2;4H{save}");
        let changed = format!("{saved}\x1B[m\x1B(B\x1B[?6l\x1B[9;9H{restore}q");
        let terminal = after((80, 24), &changed);
        assert_eq!(row_of(&terminal, 3), "...─", "{save:?}");
        assert_eq!(
            look_at(&terminal, 3, 4).text,
            Color::OfThePalette(1),
            "{save:?}"
        );
        let first_place = after((80, 24), &format!("{changed}\x1B[H"));
        assert_eq!(cursor_of(&first_place), (2, 1), "{save:?}");
    }
}

#[test]
fn a_pending_wrap_comes_back_with_the_saved_cursor() {
    let terminal = after((10, 3), "abcdefghij\x1B7\x1B[3;3H\x1B8x");
    assert_eq!(rows_of(&terminal), ["abcdefghij", "x", ""]);
}

#[test]
fn each_screen_has_its_own_saved_cursor() {
    let terminal = after(
        (80, 24),
        "\x1B[3;4H\x1B7\x1B[?47h\x1B[10;10H\x1B7\x1B[?47l\x1B8",
    );
    assert_eq!(cursor_of(&terminal), (3, 4));
}

#[test]
fn a_cursor_that_was_never_saved_is_restored_to_the_first_place_with_the_default_look() {
    let terminal = after((80, 24), "\x1B[1;31m\x1B[5;5H\x1B8x");
    assert_eq!(row_of(&terminal, 1), "x");
    assert_eq!(look_at(&terminal, 1, 1), Look::default());
}

#[test]
fn a_restore_without_a_saved_cursor_brings_back_ascii_and_places_that_count_from_row_1() {
    let restored = "\x1B[2;4r\x1B(0\x1B[?6h\x1B8q";
    let terminal = after((80, 24), restored);
    assert_eq!(row_of(&terminal, 1), "q");
    let first_place = after((80, 24), &format!("{restored}\x1B[H"));
    assert_eq!(cursor_of(&first_place), (1, 1));
}

#[test]
fn a_cursor_that_is_saved_again_replaces_the_one_before_it() {
    let text = "\x1B[3;4H\x1B7\x1B[5;6H\x1B7\x1B[9;9H\x1B8";
    assert_eq!(cursor_of(&after((80, 24), text)), (5, 6));
}

#[test]
fn a_saved_cursor_stays_saved_after_it_was_restored() {
    let once = "\x1B[3;4H\x1B7\x1B[9;9H\x1B8";
    assert_eq!(cursor_of(&after((80, 24), once)), (3, 4));
    assert_eq!(
        cursor_of(&after((80, 24), &format!("{once}\x1B[7;7H\x1B8"))),
        (3, 4)
    );
}
