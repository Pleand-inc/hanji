#![cfg(test)]

use hanji_engine::terminal::{Directory, Kind, Row, Size, Terminal};

const MOST_CODE_POINTS_AFTER_THE_FIRST: u8 = 15;
const MOST_LINES: usize = 10_000;
const MOST_BYTES_OF_THE_HISTORY: usize = 4_194_304;
const MOST_LOOKS: usize = 65_535;
const MOST_LINKS: usize = 4_096;
const MOST_BYTES_OF_THE_LINKS: usize = 1_048_576;
const MOST_BYTES_OF_AN_OPEN_STRING: usize = 1_400_000;
const MOST_BYTES_OF_A_TITLE: usize = 1_024;
const MOST_BYTES_OF_A_PATH: usize = 1_024;
const MOST_RECORDS: usize = 64;
const MOST_KEYBOARD_FLAGS: usize = 31;

pub fn assert_that_the_conditions_hold(terminal: &Terminal, case: &str) {
    let Size { columns, rows } = terminal.size();
    let cursor = terminal.cursor();
    assert!(cursor.row < rows && cursor.column < columns, "{case}");
    let history = terminal
        .rows_of_the_history(0, terminal.count_of_rows_of_the_history())
        .unwrap();
    for row in (0..rows)
        .map(|row| terminal.row(row).unwrap())
        .chain(&history)
    {
        assert_eq!(row.cells().len(), usize::from(columns), "{case}");
        assert_that_each_character_is_whole(row, case);
    }
    assert_that_each_limit_is_kept(terminal, case);
}

fn assert_that_each_character_is_whole(row: &Row, case: &str) {
    let kinds: Vec<Kind> = row.cells().iter().map(|cell| cell.kind()).collect();
    for (column, kind) in kinds.iter().enumerate() {
        let is_first = *kind == Kind::FirstOfTwo;
        let has_its_second = kinds.get(column + 1) == Some(&Kind::SecondOfTwo);
        assert_eq!(is_first, has_its_second, "{case}");
    }
    assert_ne!(kinds.first(), Some(&Kind::SecondOfTwo), "{case}");
    for cell in row.cells() {
        assert!(
            cell.further_points() <= MOST_CODE_POINTS_AFTER_THE_FIRST,
            "{case}"
        );
    }
}

fn assert_that_each_limit_is_kept(terminal: &Terminal, case: &str) {
    let path = terminal.directory().map_or("", Directory::path);
    for (name, count, most) in [
        (
            "lines of the history",
            terminal.count_of_lines_of_the_history(),
            MOST_LINES,
        ),
        (
            "bytes of the history",
            terminal.bytes_of_the_history(),
            MOST_BYTES_OF_THE_HISTORY,
        ),
        ("looks", terminal.count_of_looks(), MOST_LOOKS),
        ("links", terminal.count_of_links(), MOST_LINKS),
        (
            "bytes of the links",
            terminal.bytes_of_the_links(),
            MOST_BYTES_OF_THE_LINKS,
        ),
        (
            "bytes of the open string",
            terminal.bytes_of_the_string_that_is_read(),
            MOST_BYTES_OF_AN_OPEN_STRING,
        ),
        ("title", terminal.title().len(), MOST_BYTES_OF_A_TITLE),
        ("path", path.len(), MOST_BYTES_OF_A_PATH),
        ("records", terminal.status_records().len(), MOST_RECORDS),
        (
            "keyboard flags",
            usize::from(terminal.keyboard_flags()),
            MOST_KEYBOARD_FLAGS,
        ),
    ] {
        assert!(count <= most, "{case}: {count} {name}");
    }
}
