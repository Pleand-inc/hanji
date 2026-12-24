#![cfg(test)]

use std::ops::Range;

use hanji_engine::terminal::{Failure, Numbering, ReadHistory, Row, Terminal};

use crate::history::{change, numbered_lines, text_of};
use crate::reading::{after, numbers};

const EVERY_ROW: Range<u64> = 0..u64::MAX;

pub fn numbering_of(terminal: &Terminal) -> Numbering {
    terminal.read_the_screen(None).unwrap().numbering
}

pub fn first_row_of(terminal: &Terminal) -> Option<u64> {
    terminal
        .read_the_screen(None)
        .unwrap()
        .number_of_the_first_row
}

pub fn history_at(terminal: &Terminal, asked: &Range<u64>) -> ReadHistory {
    terminal
        .read_the_history(numbering_of(terminal), asked)
        .unwrap()
}

pub fn texts_of(history: &ReadHistory) -> Vec<String> {
    history.rows.iter().map(text_of).collect()
}

fn line_feeds(count: usize) -> String {
    "\r\n".repeat(count)
}

#[test]
fn a_row_of_the_screen_has_its_number_in_the_history_too() {
    let mut terminal = after((80, 24), &numbered_lines(130));
    assert_eq!(first_row_of(&terminal), Some(106));
    let read = terminal.read_the_screen(None).unwrap();
    assert_eq!(text_of(&read.rows[120 - 106].row), "121");
    terminal.take(line_feeds(30).as_bytes());
    let history = history_at(&terminal, &(120..121));
    assert_eq!(history.number_of_the_first_row, 120);
    assert_eq!(texts_of(&history), ["121"]);
}

#[test]
fn a_row_keeps_its_number_when_older_lines_go() {
    let mut terminal = after((80, 24), &numbered_lines(10_024));
    let before = history_at(&terminal, &(5_000..5_001));
    assert_eq!(before.number_of_the_oldest_row, 0);
    assert_eq!(texts_of(&before), ["5001"]);
    terminal.take(line_feeds(3_000).as_bytes());
    let after = history_at(&terminal, &(5_000..5_001));
    assert_eq!(after.number_of_the_oldest_row, 3_000);
    assert_eq!(texts_of(&after), ["5001"]);
}

#[test]
fn the_numbers_of_the_history_and_of_the_screen_have_no_gap() {
    let terminal = after((80, 24), &numbered_lines(100));
    let every_row = history_at(&terminal, &EVERY_ROW);
    assert_eq!(every_row.number_of_the_oldest_row, 0);
    assert_eq!(every_row.count_of_rows, 76);
    for (number, text) in (0..).zip(numbers(1, 76)) {
        let from_the_number_on = history_at(&terminal, &(number..u64::MAX));
        assert_eq!(texts_of(&from_the_number_on).first(), Some(&text));
    }
    assert_eq!(first_row_of(&terminal), Some(76));
}

#[test]
fn a_line_above_a_fixed_box_raises_the_numbers_of_the_box() {
    let text = format!("{}\x1B[1;19r\x1B[19;1H", numbered_lines(144));
    let mut terminal = after((80, 24), &text);
    let before = terminal.read_the_screen(None).unwrap();
    assert_eq!(before.number_of_the_first_row, Some(120));
    terminal.take(b"\n");
    let after = terminal.read_the_screen(Some(before.number)).unwrap();
    assert_eq!(after.numbering, before.numbering);
    assert_eq!(after.number_of_the_first_row, Some(121));
    let of_the_box: Vec<String> = after
        .rows
        .iter()
        .filter(|row| row.place >= 19)
        .map(|row| text_of(&row.row))
        .collect();
    assert_eq!(of_the_box, numbers(140, 144));
}

#[test]
fn a_range_that_begins_before_the_oldest_row_gives_the_rows_that_are_kept() {
    let terminal = after((80, 24), &numbered_lines(15_024));
    let history = history_at(&terminal, &(4_950..5_050));
    assert_eq!(history.number_of_the_oldest_row, 5_000);
    assert_eq!(history.number_of_the_first_row, 5_000);
    assert_eq!(texts_of(&history), numbers(5_001, 5_050));
}

#[test]
fn the_rows_are_the_same_when_the_columns_come_back() {
    let lines: Vec<String> = ('A'..='h')
        .map(|letter| letter.to_string().repeat(150))
        .collect();
    let mut terminal = after((200, 24), &lines.join("\r\n"));
    let content = |terminal: &Terminal| {
        let history = history_at(terminal, &EVERY_ROW);
        let ends: Vec<bool> = history.rows.iter().map(Row::ends_softly).collect();
        (texts_of(&history), ends)
    };
    let at_the_start = content(&terminal);
    assert_eq!(at_the_start.0, lines[..lines.len() - 24]);
    change(&mut terminal, 80, 24);
    assert_ne!(content(&terminal), at_the_start);
    change(&mut terminal, 200, 24);
    assert_eq!(content(&terminal), at_the_start);
}

#[test]
fn lines_that_are_longer_than_a_row_are_counted_and_given_in_rows() {
    let letters: Vec<String> = ('a'..='z')
        .cycle()
        .take(100)
        .map(|letter| letter.to_string())
        .collect();
    let lines: Vec<String> = letters.iter().map(|letter| letter.repeat(150)).collect();
    let text = format!("{}{}", lines.join("\r\n"), line_feeds(24));
    let terminal = after((80, 24), &text);
    let history = history_at(&terminal, &(0..10));
    let expected: Vec<String> = letters
        .iter()
        .take(5)
        .flat_map(|letter| [letter.repeat(80), letter.repeat(70)])
        .collect();
    assert_eq!(texts_of(&history), expected);
    assert_eq!(history.count_of_rows, 200);
}

#[test]
fn a_range_ends_with_the_history_also_while_a_picture_is_held() {
    let mut terminal = after((80, 24), &numbered_lines(224));
    for bytes in ["", "\x1B[?2026h\x1B[5S"] {
        terminal.take(bytes.as_bytes());
        let history = history_at(&terminal, &(190..290));
        assert_eq!(texts_of(&history), numbers(191, 200), "{bytes:?}");
        assert_eq!(history.count_of_rows, 200, "{bytes:?}");
    }
}

#[test]
fn a_reader_with_an_earlier_numbering_is_told_the_present_one() {
    let changes: [fn(&mut Terminal); 4] = [
        |terminal| change(terminal, 100, 24),
        |terminal| terminal.take(b"\x1B[3J"),
        |terminal| terminal.take(b"\x1Bc"),
        |terminal| change(terminal, 80, 30),
    ];
    for (place, make) in changes.iter().enumerate() {
        let mut terminal = after((80, 24), &numbered_lines(100));
        let earlier = numbering_of(&terminal);
        make(&mut terminal);
        let present = numbering_of(&terminal);
        assert_ne!(present, earlier, "change {place}");
        assert_eq!(
            terminal.read_the_history(earlier, &(0..10)).unwrap_err(),
            Failure::HistoryChanged(present),
            "change {place}"
        );
    }
}

#[test]
fn rows_that_leave_for_a_lower_screen_keep_the_numbering() {
    let mut terminal = after((80, 24), &numbered_lines(100));
    let before = numbering_of(&terminal);
    change(&mut terminal, 80, 20);
    assert_eq!(numbering_of(&terminal), before);
    assert_eq!(first_row_of(&terminal), Some(80));
    assert_eq!(texts_of(&history_at(&terminal, &(76..80))), numbers(77, 80));
}

#[test]
fn the_refusal_of_an_earlier_numbering_has_its_name() {
    let text = Failure::HistoryChanged(Numbering(7)).to_string();
    assert!(text.starts_with("history-changed"), "{text}");
}
