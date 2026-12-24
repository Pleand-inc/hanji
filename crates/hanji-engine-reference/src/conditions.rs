use std::fmt;

use hanji_engine::reader::{Event, Reader};
use hanji_engine::terminal::{Kind, Row, Terminal};

const MOST_LINES_OF_THE_HISTORY: usize = 10_000;
const MOST_BYTES_OF_THE_HISTORY: usize = 4_194_304;
const MOST_BYTES_OF_THE_TITLE: usize = 1_024;
const MOST_STATUS_RECORDS: usize = 64;
const MOST_KEYBOARD_FLAGS: u8 = 31;
const MOST_LOOKS: usize = 65_535;
const MOST_LINKS: usize = 4_096;
const MOST_BYTES_OF_THE_LINKS: usize = 1_048_576;
const MOST_CODE_POINTS_AFTER_THE_FIRST: u8 = 15;
const MOST_BYTES_OF_THE_DIRECTORY: usize = 1_024;
const MOST_BYTES_OF_A_STRING: usize = 1_400_000;
pub const MOST_BYTES_OF_THE_REPLIES: usize = 65_536;
pub const MOST_BYTES_OF_A_COPIED_TEXT: usize = 1_000_000;

const STARTS_OF_A_DCS: [&[u8]; 3] = [b">|hanji ", b"1$r", b"0$r"];
const STARTS_OF_AN_OSC: [&[u8]; 3] = [b"10;rgb:", b"11;rgb:", b"7501;?:states="];
const LAST_BYTES_OF_A_REPLY: &[u8] = b"cnRyut";

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum BrokenCondition {
    CursorOffTheScreen,
    HalfOfACharacter { row: u16 },
    RowOfAnotherWidth { row: u16 },
    LimitPassed(&'static str),
    UnknownReply,
}

impl fmt::Display for BrokenCondition {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CursorOffTheScreen => out.write_str("the cursor is not on the screen"),
            Self::HalfOfACharacter { row } => {
                write!(out, "row {} holds half of a wide character", row + 1)
            }
            Self::RowOfAnotherWidth { row } => {
                write!(out, "row {} is not as wide as the terminal", row + 1)
            }
            Self::LimitPassed(limit) => write!(out, "the limit of {limit} is passed"),
            Self::UnknownReply => out.write_str("a reply has none of the known forms"),
        }
    }
}

#[must_use]
pub fn broken_condition_of(terminal: &Terminal) -> Option<BrokenCondition> {
    let size = terminal.size();
    let cursor = terminal.cursor();
    if cursor.row >= size.rows || cursor.column >= size.columns {
        return Some(BrokenCondition::CursorOffTheScreen);
    }
    (0..size.rows)
        .find_map(|row| broken_condition_of_a_row(terminal, row))
        .or_else(|| passed_limit_of(terminal).map(BrokenCondition::LimitPassed))
}

fn broken_condition_of_a_row(terminal: &Terminal, number: u16) -> Option<BrokenCondition> {
    let columns = usize::from(terminal.size().columns);
    let Some(row) = terminal
        .row(number)
        .filter(|row| row.cells().len() == columns)
    else {
        return Some(BrokenCondition::RowOfAnotherWidth { row: number });
    };
    if holds_half_of_a_character(row) {
        return Some(BrokenCondition::HalfOfACharacter { row: number });
    }
    row.cells()
        .iter()
        .any(|cell| cell.further_points() > MOST_CODE_POINTS_AFTER_THE_FIRST)
        .then_some(BrokenCondition::LimitPassed("the points of a character"))
}

fn holds_half_of_a_character(row: &Row) -> bool {
    let mut a_second_half_is_due = false;
    for cell in row.cells() {
        if a_second_half_is_due != (cell.kind() == Kind::SecondOfTwo) {
            return true;
        }
        a_second_half_is_due = cell.kind() == Kind::FirstOfTwo;
    }
    a_second_half_is_due
}

fn passed_limit_of(terminal: &Terminal) -> Option<&'static str> {
    [
        (
            "the lines of the history",
            terminal.count_of_lines_of_the_history() > MOST_LINES_OF_THE_HISTORY,
        ),
        (
            "the bytes of the history",
            terminal.bytes_of_the_history() > MOST_BYTES_OF_THE_HISTORY,
        ),
        (
            "the title",
            terminal.title().len() > MOST_BYTES_OF_THE_TITLE,
        ),
        (
            "the status records",
            terminal.status_records().len() > MOST_STATUS_RECORDS,
        ),
        (
            "the keyboard flags",
            terminal.keyboard_flags() > MOST_KEYBOARD_FLAGS,
        ),
        ("the looks", terminal.count_of_looks() > MOST_LOOKS),
        ("the links", terminal.count_of_links() > MOST_LINKS),
        (
            "the bytes of the links",
            terminal.bytes_of_the_links() > MOST_BYTES_OF_THE_LINKS,
        ),
        (
            "the directory",
            terminal
                .directory()
                .is_some_and(|directory| directory.path().len() > MOST_BYTES_OF_THE_DIRECTORY),
        ),
        (
            "the string that is read",
            terminal.bytes_of_the_string_that_is_read() > MOST_BYTES_OF_A_STRING,
        ),
    ]
    .into_iter()
    .find_map(|(limit, is_passed)| is_passed.then_some(limit))
}

#[must_use]
pub fn broken_condition_of_the_replies(replies: &[u8]) -> Option<BrokenCondition> {
    if replies.len() > MOST_BYTES_OF_THE_REPLIES {
        return Some(BrokenCondition::LimitPassed("the replies"));
    }
    let mut reader = Reader::default();
    let mut the_last_is_whole = true;
    for byte in replies {
        let event = reader.step(*byte).event;
        the_last_is_whole = event != Event::Nothing;
        if !can_stand_in_a_reply(&event) {
            return Some(BrokenCondition::UnknownReply);
        }
    }
    (!the_last_is_whole).then_some(BrokenCondition::UnknownReply)
}

fn can_stand_in_a_reply(event: &Event) -> bool {
    match event {
        Event::Nothing => true,
        Event::ControlSequence(last) => LAST_BYTES_OF_A_REPLY.contains(last),
        Event::Osc(string) => begins_with_one_of(string, &STARTS_OF_AN_OSC),
        Event::Dcs(string) => begins_with_one_of(string, &STARTS_OF_A_DCS),
        Event::Character(_) | Event::Control(_) | Event::Escape(_) | Event::LackedMemory => false,
    }
}

fn begins_with_one_of(string: &[u8], starts: &[&[u8]]) -> bool {
    starts.iter().any(|start| string.starts_with(start))
}

#[cfg(test)]
mod tests {
    use super::{BrokenCondition, broken_condition_of, broken_condition_of_the_replies};
    use hanji_engine::terminal::{Rgb, Size, Terminal, ViewerColors};

    const EVERY_QUERY: &[u8] =
        b"\x1B[c\x1B[>c\x1B[>q\x1B[5n\x1B[6n\x1B[18t\x1B[4$p\x1B[?7$p\x1B[?u\
        \x1BP$qm\x1B\\\x1BP$q q\x1B\\\x1BP$qr\x1B\\\x1BP$qx\x1B\\\
        \x1B]10;?\x07\x1B]11;?\x1B\\\x1B]7501;?\x07";

    #[test]
    fn a_reply_to_each_query_has_a_known_form() {
        let mut terminal = Terminal::new(Size {
            columns: 80,
            rows: 24,
        })
        .unwrap();
        let color = Some(Rgb {
            red: 1,
            green: 2,
            blue: 3,
        });
        terminal.set_the_colors_of_the_viewer(ViewerColors {
            text: color,
            background: color,
        });
        terminal.take(EVERY_QUERY);
        let replies = terminal.take_the_replies();
        assert_ne!(replies, b"");
        assert_eq!(broken_condition_of_the_replies(&replies), None);
        assert_eq!(broken_condition_of(&terminal), None);
    }

    #[test]
    fn text_an_unknown_sequence_and_a_part_of_a_reply_are_no_replies() {
        for replies in [
            b"abc".as_slice(),
            b"\x1B[0n\r",
            b"\x1B[1m",
            b"\x1B[0",
            b"\x1B]2;title\x07",
            b"\x1BP2$r\x1B\\",
            b"\x1Bc",
        ] {
            assert_eq!(
                broken_condition_of_the_replies(replies),
                Some(BrokenCondition::UnknownReply)
            );
        }
    }

    #[test]
    fn more_replies_than_the_limit_are_told() {
        assert_eq!(
            broken_condition_of_the_replies(&vec![b' '; 65_537]),
            Some(BrokenCondition::LimitPassed("the replies"))
        );
    }
}
