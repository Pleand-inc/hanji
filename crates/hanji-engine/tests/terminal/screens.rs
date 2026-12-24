#![cfg(test)]

use hanji_engine::terminal::{
    Color, Directory, Look, Numbering, ScreenInUse, Status, StatusRecord, Terminal,
};

use crate::history::{history_of, numbered_lines};
use crate::reading::{
    after, cursor_of, look_at, margins_of, numbered_rows, numbers, row_of, rows_in, rows_of,
    terminal_of,
};
use crate::readings::reading_of;

const FIVE_SETTINGS: &str = "\x1B[5;10r\x1B[31m\x1B(0\x1B[?6h\x1B[?7l";

fn a_hundred_rows() -> String {
    (1..=100)
        .map(|row| format!("row {row}\r\n"))
        .collect::<Vec<_>>()
        .concat()
}

fn is_as_a_new_one(terminal: &Terminal) {
    assert_eq!(terminal.screen_in_use(), ScreenInUse::Main);
    assert_eq!(rows_of(terminal), vec![""; 24]);
    assert_eq!(cursor_of(terminal), (1, 1));
    assert_eq!(margins_of(terminal), (1, 24));
    assert!(!terminal.is_a_wrap_pending());
    assert!(!terminal.last_row_of_the_history_goes_on());
}

#[test]
fn a_box_is_drawn_with_the_set_of_line_drawing() {
    let terminal = after((80, 24), "\x1B(0lqk\x1B(Bl");
    assert_eq!(row_of(&terminal, 1), "┌─┐l");
}

#[test]
fn the_second_set_is_chosen_and_left_by_a_control() {
    let terminal = after((80, 24), "\x1B)0\x0Eq\x0Fq");
    assert_eq!(row_of(&terminal, 1), "─q");
}

#[test]
fn each_letter_from_the_low_line_to_the_tilde_has_its_character_of_line_drawing() {
    let letters: String = ('_'..='~').collect();
    let terminal = after((80, 24), &format!("\x1B(0^{letters}"));
    assert_eq!(row_of(&terminal, 1), "^ ◆▒␉␌␍␊°±␤␋┘┐┌└┼⎺⎻─⎼⎽├┤┴┬│≤≥π≠£·");
}

#[test]
fn another_letter_makes_a_set_the_one_of_ascii() {
    let terminal = after((80, 24), "\x1B(0\x1B(Aq\x1B)0\x1B)B\x0Eq");
    assert_eq!(row_of(&terminal, 1), "qq");
}

#[test]
fn a_full_screen_program_comes_and_goes() {
    let main = format!("{}\x1B[5;3H", numbered_rows(24));
    let text = format!("{main}\x1B[?1049h{}\x1B[?1049l", a_hundred_rows());
    let terminal = after((80, 24), &text);
    assert_eq!(terminal.screen_in_use(), ScreenInUse::Main);
    assert_eq!(rows_of(&terminal), numbers(1, 24));
    assert_eq!(cursor_of(&terminal), (5, 3));
}

#[test]
fn the_alternate_screen_is_empty_each_time_that_it_is_entered() {
    for mode in ["1049", "1047", "47"] {
        let text = format!("main\x1B[?{mode}hfirst\x1B[?{mode}l\x1B[?{mode}h");
        let terminal = after((80, 24), &text);
        assert_eq!(terminal.screen_in_use(), ScreenInUse::Alternate, "{mode}");
        assert_eq!(rows_of(&terminal), vec![""; 24], "{mode}");
    }
}

#[test]
fn the_older_sequences_leave_the_text_of_the_main_screen() {
    for mode in ["1047", "47"] {
        let entered = format!("{}\x1B[?{mode}h", numbered_lines(60));
        assert_eq!(rows_of(&after((80, 24), &entered)), vec![""; 24], "{mode}");
        let text = format!("{entered}{}\x1B[?{mode}l", a_hundred_rows());
        let terminal = after((80, 24), &text);
        assert_eq!(rows_of(&terminal), numbers(37, 60), "{mode}");
        assert_eq!(history_of(&terminal), numbers(1, 36), "{mode}");
    }
}

#[test]
fn the_alternate_screen_begins_without_the_background_in_use() {
    for mode in ["1049", "1047", "47"] {
        let terminal = after((80, 24), &format!("\x1B[44m\x1B[?{mode}h"));
        assert_eq!(look_at(&terminal, 1, 1), Look::default(), "{mode}");
    }
}

#[test]
fn a_switch_to_the_alternate_screen_has_no_effect_while_it_is_in_use() {
    for mode in ["1049", "1047", "47"] {
        let text = format!("\x1B[4;4H\x1B[?1049h\x1B[Htext\x1B[?{mode}h");
        let terminal = after((80, 24), &text);
        assert_eq!(row_of(&terminal, 1), "text", "{mode}");
        assert_eq!(cursor_of(&terminal), (1, 5), "{mode}");
        let left = after((80, 24), &format!("{text}\x1B[?1049l"));
        assert_eq!(cursor_of(&left), (4, 4), "{mode}");
    }
}

#[test]
fn a_switch_to_the_main_screen_has_no_effect_while_it_is_in_use() {
    for mode in ["1049", "1047", "47"] {
        let text = format!("{}\x1B[5;3H\x1B[?{mode}l", numbered_rows(24));
        let terminal = after((80, 24), &text);
        assert_eq!(rows_of(&terminal), numbers(1, 24), "{mode}");
        assert_eq!(cursor_of(&terminal), (5, 3), "{mode}");
    }
}

#[test]
fn the_cursor_keeps_its_place_at_a_switch_by_the_older_sequences() {
    for mode in ["1047", "47"] {
        let entered = format!("\x1B[5;3H\x1B[?{mode}h");
        assert_eq!(cursor_of(&after((80, 24), &entered)), (5, 3), "{mode}");
        let left = format!("{entered}\x1B[10;7H\x1B[?{mode}l");
        assert_eq!(cursor_of(&after((80, 24), &left)), (10, 7), "{mode}");
    }
}

#[test]
fn the_cursor_keeps_its_place_when_1049_enters_the_alternate_screen() {
    assert_eq!(cursor_of(&after((80, 24), "\x1B[5;3H\x1B[?1049h")), (5, 3));
}

#[test]
fn settings_of_the_alternate_screen_are_in_force_on_the_main_screen() {
    let text = format!("\x1B[?47h{FIVE_SETTINGS}\x1B[?47l");
    let terminal = after((10, 24), &format!("{text}\x1B[1;1Hqqqqqqqqqqqq"));
    assert_eq!(margins_of(&terminal), (5, 10));
    assert_eq!(row_of(&terminal, 5), "─".repeat(10));
    assert_eq!(look_at(&terminal, 5, 1).text, Color::OfThePalette(1));
    assert_eq!(row_of(&terminal, 6), "");
}

#[test]
fn the_cursor_that_1049_restores_brings_its_look_its_set_and_its_counting_of_places_back() {
    let text = format!("\x1B[?1049h{FIVE_SETTINGS}\x1B[?1049l");
    let terminal = after((10, 24), &format!("{text}\x1B[1;1Hqqqqqqqqqqqq"));
    assert_eq!(margins_of(&terminal), (5, 10));
    assert_eq!(row_of(&terminal, 1), "q".repeat(10));
    assert_eq!(look_at(&terminal, 1, 1), Look::default());
    assert_eq!(row_of(&terminal, 2), "");
}

#[test]
fn a_full_reset_makes_the_terminal_as_a_new_one() {
    let told = "\x1B]2;a title\x1B\\\x1B]7501;state=working\x1B\\";
    let used = format!(
        "{}{told}\x1B[?1049h{}abc",
        a_hundred_rows(),
        numbered_rows(24)
    );
    let mut terminal = after((80, 24), &used);
    assert!(terminal.count_of_rows_of_the_history() > 0);
    let number_before = terminal.read_the_screen(None).unwrap().number;
    terminal.take(b"\x1Bc");
    is_as_a_new_one(&terminal);
    let new_terminal = reading_of(&terminal_of(80, 24));
    let numbering = terminal.read_the_screen(None).unwrap().numbering;
    let read = reading_of(&terminal);
    assert_eq!(read.screen, new_terminal.screen);
    assert_eq!(read.present_rows, new_terminal.present_rows);
    assert_eq!(read.history, new_terminal.history);
    assert_eq!(
        read.told
            .replace(&format!("{numbering:?}"), &format!("{:?}", Numbering(0))),
        new_terminal.told
    );
    assert!(terminal.read_the_screen(None).unwrap().number > number_before);
}

#[test]
fn a_full_reset_sets_back_every_setting_on_both_screens() {
    let settings = "\x1B[3g\x1B[4h\x1B[5;5H\x1B7";
    let used = format!("{FIVE_SETTINGS}{settings}\x1B)0\x0E\x1B[?47h\x1B[6;6H\x1B7\x1Bc");
    is_as_a_new_one(&after((80, 24), &used));
    for restored in ["\x1B[9;9H\x1B8", "\x1B[?47h\x1B[9;9H\x1B8"] {
        let terminal = after((80, 24), &format!("{used}{restored}"));
        assert_eq!(cursor_of(&terminal), (1, 1), "{restored:?}");
    }
    let written = after((80, 24), &format!("{used}q\tab\x1B[Hx"));
    assert_eq!(row_of(&written, 1), "x.......ab");
    assert_eq!(look_at(&written, 1, 1), Look::default());
    let full = after((80, 24), &format!("{used}{}", "q".repeat(81)));
    assert_eq!(rows_in(&full, 1, 2), ["q".repeat(80), "q".to_owned()]);
}

#[test]
fn a_full_reset_on_the_main_screen_forgets_the_cursor_saved_on_the_alternate_screen() {
    let text = "\x1B[?47h\x1B[6;6H\x1B7\x1B[?47l\x1Bc\x1B[?47h\x1B[9;9H\x1B8";
    assert_eq!(cursor_of(&after((80, 24), text)), (1, 1));
}

#[test]
fn a_soft_reset_leaves_the_text_and_the_place_of_the_cursor() {
    let text = format!(
        "{}\x1B]7501;state=working\x1B\\{FIVE_SETTINGS}\x1B[4h\x1B[3;5H",
        numbered_lines(60)
    );
    let terminal = after((80, 24), &format!("{text}\x1B[!p"));
    assert_eq!(rows_of(&terminal), numbers(37, 60));
    assert_eq!(history_of(&terminal), numbers(1, 36));
    let statuses: Vec<Status> = terminal
        .status_records()
        .iter()
        .map(StatusRecord::status)
        .collect();
    assert_eq!(statuses, [Status::Working]);
    assert_eq!(cursor_of(&terminal), (7, 5));
    assert_eq!(margins_of(&terminal), (1, 24));
}

#[test]
fn a_soft_reset_sets_back_the_look_the_sets_the_modes_and_the_saved_cursor() {
    let reset = format!("{FIVE_SETTINGS}\x1B[4h\x1B[3;5H\x1B7\x1B[!p");
    let written = after((10, 24), &format!("{reset}\x1B[Hab\x1B[Hqqqqqqqqqqqq"));
    assert_eq!(rows_in(&written, 1, 2), ["q".repeat(10), "qq".to_owned()]);
    assert_eq!(look_at(&written, 1, 1), Look::default());
    let restored = after((10, 24), &format!("{reset}\x1B8"));
    assert_eq!(cursor_of(&restored), (1, 1));
}

#[test]
fn a_soft_reset_leaves_the_cursor_that_was_saved_on_the_other_screen() {
    let saved_on_each = "\x1B[3;4H\x1B7\x1B[?47h\x1B[10;10H\x1B7";
    let mut terminal = after((80, 24), &format!("{saved_on_each}\x1B[!p\x1B8"));
    assert_eq!(cursor_of(&terminal), (1, 1));
    terminal.take(b"\x1B[?47l\x1B8");
    assert_eq!(cursor_of(&terminal), (3, 4));
}

#[test]
fn a_soft_reset_leaves_the_tab_stops_and_the_screen_in_use() {
    let terminal = after((80, 24), "\x1B[3g\x1B[?47htext\x1B[!p\r\t");
    assert_eq!(terminal.screen_in_use(), ScreenInUse::Alternate);
    assert_eq!(row_of(&terminal, 1), "text");
    assert_eq!(cursor_of(&terminal), (1, 80));
}

#[test]
fn a_soft_reset_leaves_the_title_the_directory_and_a_stop_that_a_program_set() {
    let told = "\x1B]2;one\x1B\\\x1B]7;file:///tmp\x1B\\";
    let terminal = after((80, 24), &format!("{told}\x1B[3g\x1B[5G\x1BH\x1B[!p\r\t"));
    assert_eq!(cursor_of(&terminal), (1, 5));
    assert_eq!(terminal.title(), "one");
    assert_eq!(terminal.directory().map(Directory::path), Some("/tmp"));
}
