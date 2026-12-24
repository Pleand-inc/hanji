#![cfg(test)]

use hanji_engine::terminal::{Kind, Look, Place, Size, Terminal};

pub fn terminal_of(columns: u16, rows: u16) -> Terminal {
    Terminal::new(Size { columns, rows }).unwrap()
}

pub fn after(size: (u16, u16), text: &str) -> Terminal {
    after_bytes(size, text.as_bytes())
}

pub fn after_bytes(size: (u16, u16), bytes: &[u8]) -> Terminal {
    let mut terminal = terminal_of(size.0, size.1);
    terminal.take(bytes);
    terminal
}

pub fn row_of(terminal: &Terminal, row: u16) -> String {
    let mut text = String::new();
    for column in 0..terminal.size().columns {
        let place = Place {
            row: row - 1,
            column,
        };
        let cell = terminal.cell(place).unwrap();
        match cell.kind {
            Kind::Empty => text.push('.'),
            Kind::OneCell | Kind::FirstOfTwo => text.extend(cell.points.as_slice()),
            Kind::SecondOfTwo => {}
        }
    }
    text.trim_end_matches('.').to_owned()
}

pub fn rows_of(terminal: &Terminal) -> Vec<String> {
    (1..=terminal.size().rows)
        .map(|row| row_of(terminal, row))
        .collect()
}

pub fn rows_in(terminal: &Terminal, first: u16, last: u16) -> Vec<String> {
    (first..=last).map(|row| row_of(terminal, row)).collect()
}

pub fn cursor_of(terminal: &Terminal) -> (u16, u16) {
    let place = terminal.cursor();
    (place.row + 1, place.column + 1)
}

pub fn margins_of(terminal: &Terminal) -> (u16, u16) {
    let margins = terminal.margins();
    (margins.first + 1, margins.end)
}

pub fn look_at(terminal: &Terminal, row: u16, column: u16) -> Look {
    let place = Place {
        row: row - 1,
        column: column - 1,
    };
    terminal.cell(place).unwrap().look
}

pub fn ends_softly(terminal: &Terminal, row: u16) -> bool {
    terminal.row(row - 1).unwrap().ends_softly()
}

pub fn to(row: u16, column: u16) -> String {
    format!("\x1B[{row};{column}H")
}

pub fn numbered_rows(rows: u16) -> String {
    (1..=rows)
        .map(|row| format!("{}{row}", to(row, 1)))
        .collect::<Vec<_>>()
        .concat()
}

pub fn full_of_letters(columns: u16, rows: u16) -> String {
    let letters = "x".repeat(usize::from(columns));
    (1..=rows)
        .map(|row| format!("{}{letters}", to(row, 1)))
        .collect::<Vec<_>>()
        .concat()
}

pub fn numbers(first: u16, last: u16) -> Vec<String> {
    (first..=last).map(|number| number.to_string()).collect()
}

#[test]
fn a_new_terminal_is_empty_with_the_cursor_in_its_first_place() {
    let terminal = terminal_of(10, 3);
    assert_eq!(rows_of(&terminal), ["", "", ""]);
    assert_eq!(cursor_of(&terminal), (1, 1));
    assert!(!terminal.is_a_wrap_pending());
    assert_eq!(terminal.row(3).map(|row| row.cells().len()), None);
}

#[test]
fn the_character_before_the_cursor_is_the_one_that_ends_left_of_it() {
    let place = |text: &str| {
        after((10, 2), text)
            .place_of_the_character_before_the_cursor()
            .map(|place| place.column + 1)
    };
    assert_eq!(place(""), None);
    assert_eq!(place("ab"), Some(2));
    assert_eq!(place("ab\x1B[5G"), None);
    assert_eq!(place("ab\r"), None);
}

#[test]
fn the_character_before_the_cursor_is_that_of_the_last_column_while_the_cursor_stays_there() {
    let place = |text: &str| {
        after((10, 2), text)
            .place_of_the_character_before_the_cursor()
            .map(|place| (place.row + 1, place.column + 1))
    };
    assert_eq!(place("abcdefghij"), Some((1, 10)));
    assert_eq!(place("\x1B[?7labcdefghij"), Some((1, 10)));
    assert_eq!(place("abcdefghij\x1B[?7l"), Some((1, 10)));
    assert_eq!(place("abcdefghij\x1B[10G"), Some((1, 9)));
}

#[test]
fn the_character_before_the_cursor_begins_two_cells_back_when_it_is_of_two_cells() {
    let place = |text: &str| {
        after((10, 2), text)
            .place_of_the_character_before_the_cursor()
            .map(|place| place.column + 1)
    };
    assert_eq!(place("a한"), Some(2));
    assert_eq!(place("a한\x08"), None);
}
