#![cfg(test)]

use hanji_engine::terminal::{Place, ReadScreen, ScreenInUse, Size, Terminal};

use crate::history::{WrittenCell, cells_of, change, numbered_lines, text_of};
use crate::reading::{after, full_of_letters, numbered_rows, numbers, to};

const EVERY_ROW_OF_FIVE: [u16; 5] = [1, 2, 3, 4, 5];

pub fn rows_in_read(read: &ReadScreen) -> Vec<u16> {
    read.rows.iter().map(|row| row.place + 1).collect()
}

pub fn texts_in(read: &ReadScreen) -> Vec<String> {
    read.rows.iter().map(|row| text_of(&row.row)).collect()
}

pub fn number_of(terminal: &Terminal) -> u64 {
    terminal.read_the_screen(None).unwrap().number
}

fn read_after(terminal: &mut Terminal, bytes: &str) -> ReadScreen {
    let number = number_of(terminal);
    terminal.take(bytes.as_bytes());
    terminal.read_the_screen(Some(number)).unwrap()
}

fn five_full_rows_with_the_cursor_in_the_middle() -> Terminal {
    after((5, 5), &format!("{}{}", full_of_letters(5, 5), to(3, 3)))
}

#[test]
fn one_letter_gives_its_row_whole() {
    let mut terminal = after((80, 24), "one\r\ntwo\r\nthree\x1B[2;4H");
    let read = read_after(&mut terminal, "x");
    assert_eq!(rows_in_read(&read), [2]);
    assert_eq!(texts_in(&read), ["twox"]);
    assert_eq!(read.rows[0].row.cells().len(), 80);
}

#[test]
fn each_change_gives_the_rows_that_it_changed() {
    for (bytes, rows) in [
        ("x", &[3][..]),
        ("\u{301}", &[3]),
        ("\x1B[b", &[3]),
        ("\x1B[4hx", &[3]),
        ("\x1B]8;;https://example.com\x1B\\x", &[3]),
        ("\x1B[X", &[3]),
        ("\x1B[@", &[3]),
        ("\x1B[P", &[3]),
        ("\x1B[K", &[3]),
        ("\x1B[1K", &[3]),
        ("\x1B[2K", &[3]),
        ("\x1B[J", &[3, 4, 5]),
        ("\x1B[1J", &[1, 2, 3]),
        ("\x1B[2J", &EVERY_ROW_OF_FIVE),
        ("\x1B[L", &[3, 4, 5]),
        ("\x1B[M", &[3, 4, 5]),
        ("\x1B[S", &EVERY_ROW_OF_FIVE),
        ("\x1B[T", &EVERY_ROW_OF_FIVE),
        ("\x1Bc", &EVERY_ROW_OF_FIVE),
    ] {
        let read = read_after(&mut five_full_rows_with_the_cursor_in_the_middle(), bytes);
        assert_eq!(rows_in_read(&read), rows, "{bytes:?}");
    }
}

#[test]
fn what_changes_no_cell_gives_no_row() {
    for bytes in [
        "\r",
        "\n",
        "\t",
        "\x1B7\x1B8",
        "\x1B[31m",
        "\x1B[2;4r",
        "\x1B[?25l",
        "\x1B[?2004h",
        "\x1B]2;title\x1B\\",
        "\x1B]8;;https://example.com\x1B\\",
    ] {
        let read = read_after(&mut five_full_rows_with_the_cursor_in_the_middle(), bytes);
        assert_eq!(rows_in_read(&read), [0; 0], "{bytes:?}");
    }
}

#[test]
fn a_row_changes_when_its_line_begins_or_ceases_to_go_on_in_the_next() {
    let mut terminal = after((5, 3), "abcde");
    let begins = read_after(&mut terminal, "f");
    assert_eq!(rows_in_read(&begins), [1, 2]);
    assert!(begins.rows[0].row.ends_softly());
    let ceases = read_after(&mut terminal, "\x1B[2;1H\x1B[K");
    assert_eq!(rows_in_read(&ceases), [1, 2]);
    assert!(!ceases.rows[0].row.ends_softly());
}

#[test]
fn a_second_read_without_a_byte_between_gives_no_row() {
    let terminal = after((80, 24), "text");
    let first = terminal.read_the_screen(None).unwrap();
    let second = terminal.read_the_screen(Some(first.number)).unwrap();
    assert_eq!(rows_in_read(&second), [0; 0]);
    assert_eq!(second.number, first.number);
}

#[test]
fn a_cursor_that_moved_is_told_without_a_row() {
    let mut terminal = after((80, 24), "text");
    let read = read_after(&mut terminal, "\x1B[7;9H");
    assert_eq!(rows_in_read(&read), [0; 0]);
    assert_eq!(read.cursor, Place { row: 6, column: 8 });
}

#[test]
fn every_row_is_given_after_a_switch_of_the_screen() {
    let mut terminal = after((5, 5), &numbered_rows(5));
    let entered = read_after(&mut terminal, "\x1B[?1049h");
    assert_eq!(rows_in_read(&entered), EVERY_ROW_OF_FIVE);
    assert_eq!(texts_in(&entered), [""; 5]);
    let left = read_after(&mut terminal, "\x1B[?1049l");
    assert_eq!(rows_in_read(&left), EVERY_ROW_OF_FIVE);
    assert_eq!(texts_in(&left), numbers(1, 5));
}

#[test]
fn every_row_is_given_after_a_change_of_the_size() {
    for (columns, rows) in [(6, 5), (5, 4), (5, 6)] {
        let mut terminal = after((5, 5), &numbered_rows(3));
        let number = number_of(&terminal);
        change(&mut terminal, columns, rows);
        let read = terminal.read_the_screen(Some(number)).unwrap();
        let every_row: Vec<u16> = (1..=rows).collect();
        assert_eq!(rows_in_read(&read), every_row, "{columns} by {rows}");
        assert_eq!(read.size, Size { columns, rows });
    }
}

#[test]
fn a_read_without_a_number_or_with_one_above_the_present_gives_every_row() {
    let terminal = after((5, 5), &numbered_rows(5));
    let present = number_of(&terminal);
    for since in [None, Some(present + 1), Some(u64::MAX)] {
        let read = terminal.read_the_screen(since).unwrap();
        assert_eq!(rows_in_read(&read), EVERY_ROW_OF_FIVE, "{since:?}");
        assert_eq!(read.number, present, "{since:?}");
    }
}

#[test]
fn the_number_of_the_first_row_comes_with_the_rows_of_the_main_screen_alone() {
    let mut terminal = after((80, 24), &numbered_lines(144));
    let before = terminal.read_the_screen(None).unwrap();
    assert_eq!(before.number_of_the_first_row, Some(120));
    let scrolled = read_after(&mut terminal, &"\n".repeat(5));
    assert_eq!(scrolled.number_of_the_first_row, Some(125));
    let on_the_alternate_screen = read_after(&mut terminal, "\x1B[?1049h");
    assert_eq!(on_the_alternate_screen.numbering, scrolled.numbering);
    assert_eq!(on_the_alternate_screen.number_of_the_first_row, None);
}

#[test]
fn the_number_of_the_oldest_row_comes_with_the_rows_of_the_main_screen_alone() {
    let mut terminal = after((80, 24), &numbered_lines(10_024));
    let before = terminal.read_the_screen(None).unwrap();
    assert_eq!(before.number_of_the_oldest_row, Some(0));
    let without_the_first_rows = read_after(&mut terminal, &"\r\n".repeat(100));
    assert_eq!(without_the_first_rows.number_of_the_oldest_row, Some(100));
    let on_the_alternate_screen = read_after(&mut terminal, "\x1B[?1049h");
    assert_eq!(on_the_alternate_screen.number_of_the_oldest_row, None);
}

#[test]
fn a_scroll_inside_margins_gives_the_rows_between_them() {
    let mut terminal = after((80, 24), &format!("{}\x1B[5;10r", numbered_rows(24)));
    let read = read_after(&mut terminal, "\x1B[S");
    let between_the_margins: Vec<u16> = (5..=10).collect();
    assert_eq!(rows_in_read(&read), between_the_margins);
}

#[test]
fn the_size_the_screen_the_modes_and_the_cursor_come_with_the_rows() {
    let terminal = after((80, 24), "\x1B[?1049h\x1B[?2004h\x1B[3;4H");
    let read = terminal.read_the_screen(None).unwrap();
    assert_eq!(
        read.size,
        Size {
            columns: 80,
            rows: 24
        }
    );
    assert_eq!(read.screen_in_use, ScreenInUse::Alternate);
    assert!(read.input_modes.paste_is_marked);
    assert_eq!(read.cursor, Place { row: 2, column: 3 });
}

#[test]
fn a_row_is_given_with_its_looks_its_links_and_its_further_code_points() {
    let text = "e\u{301}\x1B[31m한\x1B]8;;https://example.com\x1B\\link\x1B]8;;\x1B\\";
    let terminal = after((20, 1), text);
    let read = terminal.read_the_screen(None).unwrap();
    let given = cells_of(&terminal, &read.rows[0].row);
    assert_eq!(given, cells_of(&terminal, terminal.row(0).unwrap()));
    assert_eq!(given[3].3.as_deref(), Some("https://example.com"));
}

type ContentOfARow = (Vec<WrittenCell>, bool);

fn put_over(rows: &mut Vec<ContentOfARow>, terminal: &Terminal, read: &ReadScreen) {
    rows.resize(usize::from(read.size.rows), (Vec::new(), false));
    for row in &read.rows {
        rows[usize::from(row.place)] = (cells_of(terminal, &row.row), row.row.ends_softly());
    }
}

fn a_part_of_the_output(number: u32) -> String {
    match number % 10 {
        0 => format!("line {number}\r\n"),
        1 => format!("\x1B[3;2H\x1B[3{}mred", number % 8),
        2 => "\x1B[2;5r\x1B[5;1H\n\x1B[r".to_owned(),
        3 => format!("\x1B[1;1H{}", "wrapped ".repeat(4)),
        4 => "\x1B[?1049h\x1B[2;2Halternate".to_owned(),
        5 => "\x1B[4;1H\x1B[K\x1B[?2026h\x1B[1;1Hheld".to_owned(),
        6 => "\x1B[2J\x1B[6;1Hdrawn".to_owned(),
        7 => "\x1B[?2026l\x1B[?1049l".to_owned(),
        8 => "\x1B[2;1H\x1B[2L\x1B[1P".to_owned(),
        _ => "\x1B[6;1H\n\n".to_owned(),
    }
}

#[test]
fn two_readers_of_different_speed_have_the_same_screen() {
    let mut terminal = after((12, 6), "");
    let mut first_number = number_of(&terminal);
    let slow_number = first_number;
    let full = terminal.read_the_screen(None).unwrap();
    let mut of_the_first = Vec::new();
    put_over(&mut of_the_first, &terminal, &full);
    let mut of_the_slow = of_the_first.clone();
    for number in 0..100 {
        terminal.take(a_part_of_the_output(number).as_bytes());
        let read = terminal.read_the_screen(Some(first_number)).unwrap();
        first_number = read.number;
        put_over(&mut of_the_first, &terminal, &read);
        let mut expected = Vec::new();
        put_over(
            &mut expected,
            &terminal,
            &terminal.read_the_screen(None).unwrap(),
        );
        assert_eq!(of_the_first, expected, "after the part {number}");
    }
    let read = terminal.read_the_screen(Some(slow_number)).unwrap();
    put_over(&mut of_the_slow, &terminal, &read);
    assert_eq!(of_the_slow, of_the_first);
}
