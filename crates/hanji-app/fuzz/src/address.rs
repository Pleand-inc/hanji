use hanji_app::contents::text::{Link, Position};
use hanji_app::contents::{Contents, modes_that_no_program_set};
use hanji_protocol::numbers::{Numbering, SequenceNumber, Size, TerminalNumber};
use hanji_protocol::row::Row;
use hanji_protocol::screen::{ChangedRow, Cursor, CursorShape, Screen, ScreenInUse};

use crate::fault::{Fault, demand};
use crate::page::Page;

const FEWEST_COLUMNS: u16 = 2;
const BYTES_BEFORE_THE_TEXT: usize = 3;
const MOST_BYTES_OF_AN_ADDRESS: usize = 2_083;
const BEGINNINGS: [&str; 2] = ["http://", "https://"];

pub fn find_an_address(bytes: &[u8]) -> Result<(), Fault> {
    let Some((chosen, text)) = bytes.split_first_chunk::<BYTES_BEFORE_THE_TEXT>() else {
        return Ok(());
    };
    let [columns, row, column] = chosen.map(u16::from);
    let columns = FEWEST_COLUMNS + columns;
    let rows = Page::rows_of(&String::from_utf8_lossy(text), columns);
    let Ok(count) = u16::try_from(rows.len()) else {
        return Ok(());
    };
    let position = Position {
        row: u64::from(row.checked_rem(count).unwrap_or(0)),
        column: column.checked_rem(columns).unwrap_or(0),
    };
    let size = Size {
        columns,
        rows: count,
    };
    let mut contents = Contents::default();
    contents.take(screen_of(rows, size));
    contents
        .link_at(position)
        .map_or(Ok(()), |link| check(&link, (&contents, position)))
}

fn screen_of(rows: Vec<Row>, size: Size) -> Screen {
    Screen {
        terminal: TerminalNumber(1),
        sequence: SequenceNumber {
            engine: 1,
            change: 1,
        },
        size,
        in_use: ScreenInUse::Alternate,
        numbering: Numbering(1),
        cursor: Cursor {
            row: 0,
            column: 0,
            is_shown: true,
            shape: CursorShape::OfTheViewer,
            blinks: None,
        },
        modes: modes_that_no_program_set(),
        rows: (0..)
            .zip(rows)
            .map(|(place, row)| ChangedRow { place, row })
            .collect(),
        more_follows: false,
    }
}

fn check(link: &Link, (contents, position): (&Contents, Position)) -> Result<(), Fault> {
    let Link { span, address } = link;
    demand(
        span.holds(position),
        "an address is found where it was looked for",
    )?;
    demand(
        BEGINNINGS
            .iter()
            .any(|beginning| address.starts_with(beginning)),
        "an address begins as one of the web",
    )?;
    demand(
        address.len() <= MOST_BYTES_OF_AN_ADDRESS,
        "an address is within its bound",
    )?;
    let part_of_its_line: String = (span.start.row..=span.end.row)
        .filter_map(|number| Some(span.text_in(number, contents.row(number)?)))
        .collect();
    demand(
        part_of_its_line == *address,
        "an address is a part of its line",
    )
}

#[cfg(test)]
mod tests {
    use super::find_an_address;
    use std::fs;
    use std::path::Path;

    #[test]
    fn each_seed_passes_with_each_column() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("seeds/address");
        for entry in fs::read_dir(folder).unwrap() {
            let file = entry.unwrap().path();
            let mut bytes = fs::read(&file).unwrap();
            for column in 0..=u8::MAX {
                bytes[2] = column;
                if let Err(fault) = find_an_address(&bytes) {
                    panic!("{} at {column}: {fault}", file.display());
                }
            }
        }
    }

    #[test]
    fn an_address_of_one_letter_a_row_and_bytes_that_are_no_text_pass() {
        for bytes in [
            b"".as_slice(),
            b"\0\0",
            b"\0\0\0",
            b"\0\x02\x01https://a.b/c",
            b"\x10\0\x02http://\xFF\xED\x95",
            b"\x10\0\x02http://)))...",
        ] {
            if let Err(fault) = find_an_address(bytes) {
                panic!("{}: {fault}", bytes.escape_ascii());
            }
        }
    }

    #[test]
    fn an_address_past_its_bound_passes() {
        for count in [2_063, 2_064] {
            let text = format!("https://example.com/{}", "a".repeat(count));
            let bytes = [b"\xFF\0\0".as_slice(), text.as_bytes()].concat();
            assert!(find_an_address(&bytes).is_ok(), "{count}");
        }
    }
}
