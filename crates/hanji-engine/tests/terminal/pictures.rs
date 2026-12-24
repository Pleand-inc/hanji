#![cfg(test)]

use hanji_engine::terminal::{CursorLook, Place, ScreenInUse, Size, Terminal};

use crate::history::{change, numbered_lines};
use crate::numbering::{history_at, texts_of};
use crate::reading::{after, numbers, row_of};
use crate::reads::{number_of, rows_in_read, texts_in};

const BEGIN: &str = "\x1B[?2026h";
const END: &str = "\x1B[?2026l";
const DRAW_NEW: &str = "\x1B[2J\x1B[Hnew";

fn first_row_read(terminal: &Terminal) -> String {
    texts_in(&terminal.read_the_screen(None).unwrap()).swap_remove(0)
}

fn take(terminal: &mut Terminal, parts: &[&str]) {
    terminal.take(parts.concat().as_bytes());
}

#[test]
fn a_read_in_the_middle_gives_the_screen_as_it_was_at_the_beginning() {
    let mut terminal = after((10, 3), "old");
    take(&mut terminal, &[BEGIN, DRAW_NEW]);
    let held = terminal.read_the_screen(None).unwrap();
    assert_eq!(texts_in(&held), ["old", "", ""]);
    assert_eq!(terminal.number_of_the_held_picture(), Some(held.number));
    take(&mut terminal, &[END]);
    let read = terminal.read_the_screen(Some(held.number)).unwrap();
    assert_eq!(texts_in(&read), ["new", "", ""]);
    assert_eq!(terminal.number_of_the_held_picture(), None);
}

#[test]
fn a_second_beginning_changes_nothing() {
    let mut terminal = after((10, 3), "old");
    take(&mut terminal, &[BEGIN, DRAW_NEW, BEGIN]);
    assert_eq!(first_row_read(&terminal), "old");
}

#[test]
fn a_picture_that_ends_as_the_next_begins_is_read_whole() {
    let mut terminal = after((10, 3), "old");
    let number = number_of(&terminal);
    take(
        &mut terminal,
        &[BEGIN, DRAW_NEW, END, BEGIN, "\x1B[2J\x1B[Hnext"],
    );
    let read = terminal.read_the_screen(Some(number)).unwrap();
    assert_eq!(texts_in(&read), ["new", "", ""]);
}

#[test]
fn a_row_that_is_written_on_both_sides_of_the_beginning_is_given_after_the_end() {
    let mut terminal = after((10, 3), "");
    let number = number_of(&terminal);
    take(&mut terminal, &["a", BEGIN, "b"]);
    let held = terminal.read_the_screen(Some(number)).unwrap();
    assert_eq!(texts_in(&held), ["a"]);
    take(&mut terminal, &[END]);
    let read = terminal.read_the_screen(Some(held.number)).unwrap();
    assert_eq!(rows_in_read(&read), [1]);
    assert_eq!(texts_in(&read), ["ab"]);
}

#[test]
fn a_row_that_did_not_change_is_not_given_again_while_a_picture_is_held() {
    let mut terminal = after((10, 3), "old");
    take(&mut terminal, &[BEGIN, DRAW_NEW, "\x1B[?1049h\x1B[?1049l"]);
    let held = terminal.read_the_screen(None).unwrap();
    let again = terminal.read_the_screen(Some(held.number)).unwrap();
    assert_eq!(rows_in_read(&again), [0; 0]);
}

#[test]
fn a_row_that_leaves_in_the_middle_is_on_the_screen_and_not_in_the_history() {
    let mut terminal = after((80, 24), &numbered_lines(100));
    take(&mut terminal, &[BEGIN, "\x1B[5S"]);
    let mut rows = texts_of(&history_at(&terminal, &(0..u64::MAX)));
    assert_eq!(rows, numbers(1, 76));
    rows.append(&mut texts_in(&terminal.read_the_screen(None).unwrap()));
    assert_eq!(rows, numbers(1, 100));
}

#[test]
fn the_end_of_the_history_goes_on_as_it_did_at_the_beginning() {
    let mut terminal = after((5, 2), "abcdefghijklm");
    take(&mut terminal, &[BEGIN, "\x1B[2J"]);
    let ends_softly = |terminal: &Terminal| {
        let history = history_at(terminal, &(0..1));
        assert_eq!(texts_of(&history), ["abcde"]);
        history.rows[0].ends_softly()
    };
    assert!(ends_softly(&terminal));
    take(&mut terminal, &[END]);
    assert!(!ends_softly(&terminal));
}

#[test]
fn the_cursor_is_held_and_the_modes_of_the_input_are_the_present_ones() {
    let mut terminal = after((80, 24), "\x1B[4 q\x1B[3;4H");
    let look = terminal.cursor_look();
    take(
        &mut terminal,
        &[BEGIN, "\x1B[9;9H\x1B[?25l\x1B[6 q\x1B[?2004h\x1B[>1u"],
    );
    let read = terminal.read_the_screen(None).unwrap();
    assert_eq!(read.cursor, Place { row: 2, column: 3 });
    assert_eq!(read.cursor_look, look);
    assert!(read.cursor_look.is_shown);
    assert!(read.input_modes.paste_is_marked);
    assert_eq!(read.keyboard_flags, 1);
    take(&mut terminal, &[END]);
    let after_the_end = terminal.read_the_screen(None).unwrap().cursor_look;
    assert_eq!(
        after_the_end,
        CursorLook {
            is_shown: false,
            ..terminal.cursor_look()
        }
    );
    assert_ne!(after_the_end, look);
}

#[test]
fn a_history_that_is_cleared_in_the_middle_is_gone_at_once() {
    let mut terminal = after(
        (80, 24),
        &format!("{}\x1B[2J\x1B[Hold", numbered_lines(124)),
    );
    let before = terminal.read_the_screen(None).unwrap();
    take(&mut terminal, &[BEGIN, "\x1B[3J", DRAW_NEW]);
    let held = terminal.read_the_screen(None).unwrap();
    assert_eq!(texts_in(&held)[0], "old");
    assert_eq!(held.numbering, before.numbering);
    assert_eq!(held.number_of_the_first_row, Some(100));
    assert_eq!(held.number_of_the_oldest_row, Some(100));
    let history = terminal
        .read_the_history(held.numbering, &(0..100))
        .unwrap();
    assert_eq!(texts_of(&history), [""; 0]);
    assert_eq!(history.count_of_rows, 0);
    take(&mut terminal, &[END]);
    let after_the_end = terminal.read_the_screen(None).unwrap();
    assert_eq!(texts_in(&after_the_end)[0], "new");
    assert_ne!(after_the_end.numbering, held.numbering);
}

#[test]
fn lines_that_go_at_the_limit_in_the_middle_are_gone_at_once() {
    let mut terminal = after((80, 24), &numbered_lines(10_024));
    take(&mut terminal, &[BEGIN, &"\r\n".repeat(100)]);
    let history = history_at(&terminal, &(0..102));
    assert_eq!(history.number_of_the_oldest_row, 100);
    assert_eq!(history.count_of_rows, 9_900);
    assert_eq!(texts_of(&history), numbers(101, 102));
}

#[test]
fn a_switch_of_the_screen_in_the_middle_is_seen_after_the_end() {
    let mut terminal = after((10, 3), "old");
    take(&mut terminal, &[BEGIN, "\x1B[?1049h\x1B[Hnew"]);
    let held = terminal.read_the_screen(None).unwrap();
    assert_eq!(held.screen_in_use, ScreenInUse::Main);
    assert_eq!(texts_in(&held)[0], "old");
    take(&mut terminal, &[END]);
    let read = terminal.read_the_screen(Some(held.number)).unwrap();
    assert_eq!(read.screen_in_use, ScreenInUse::Alternate);
    assert_eq!(texts_in(&read), ["new", "", ""]);
}

#[test]
fn an_alternate_screen_that_is_left_in_the_middle_is_read_until_the_end() {
    let mut terminal = after((10, 3), "main\x1B[?1049h\x1B[Hpicture");
    take(&mut terminal, &[BEGIN, "\x1B[?1049l"]);
    let held = terminal.read_the_screen(None).unwrap();
    assert_eq!(held.screen_in_use, ScreenInUse::Alternate);
    assert_eq!(texts_in(&held)[0], "picture");
    take(&mut terminal, &[END]);
    assert_eq!(first_row_read(&terminal), "main");
}

#[test]
fn a_reset_ends_the_picture() {
    let mut terminal = after((10, 3), "old");
    take(&mut terminal, &[BEGIN, "half\x1Bc"]);
    assert_eq!(terminal.number_of_the_held_picture(), None);
    assert_eq!(first_row_read(&terminal), "");
}

#[test]
fn a_soft_reset_leaves_the_picture_held() {
    let mut terminal = after((10, 3), "old");
    take(&mut terminal, &[BEGIN, DRAW_NEW, "\x1B[!p"]);
    assert_eq!(first_row_read(&terminal), "old");
}

#[test]
fn the_caller_ends_a_picture_that_does_not_end() {
    let mut terminal = after((10, 3), "");
    take(&mut terminal, &[BEGIN, "half"]);
    let held = terminal.read_the_screen(None).unwrap();
    assert_eq!(texts_in(&held)[0], "");
    terminal.end_the_picture();
    let read = terminal.read_the_screen(Some(held.number)).unwrap();
    assert_eq!(texts_in(&read), ["half"]);
}

#[test]
fn a_program_begins_another_picture_after_the_caller_ended_one() {
    let mut terminal = after((10, 3), "");
    take(&mut terminal, &[BEGIN, "half"]);
    terminal.end_the_picture();
    take(&mut terminal, &[BEGIN, DRAW_NEW]);
    assert_eq!(first_row_read(&terminal), "half");
}

#[test]
fn a_change_of_the_size_ends_the_picture() {
    let mut terminal = after((10, 3), "old");
    take(&mut terminal, &[BEGIN, DRAW_NEW]);
    let held = terminal.read_the_screen(None).unwrap();
    change(&mut terminal, 12, 4);
    let read = terminal.read_the_screen(Some(held.number)).unwrap();
    assert_eq!(
        read.size,
        Size {
            columns: 12,
            rows: 4
        }
    );
    assert_eq!(texts_in(&read), ["new", "", "", ""]);
    assert_eq!(row_of(&terminal, 1), "new");
}
