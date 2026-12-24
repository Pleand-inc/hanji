#![cfg(test)]

use hanji_engine::terminal::{Failure, Kind, Size, Terminal};

use crate::reading::{after, row_of, terminal_of};
use crate::readings::reading_of;

const CUTS: usize = 1_000;
const FORM: [u8; 4] = [1, 0, 0, 0];
const MOST_RECORDS: usize = 64;
const MOST_LINES: usize = 10_000;
const MOST_BYTES_OF_THE_HISTORY: usize = 4_194_304;
const MOST_PLACES_THAT_FIT_INTO_THE_BYTES: u32 = 4_194_304 / 12;
const BYTES_OF_A_BLOCK: usize = 65_536;
const MOST_BLOCKS_THAT_FIT_INTO_THE_BYTES: usize = 63;
const GAP: u8 = 2;

pub const RECORDING: [&str; 26] = [
    "\x1B]0;the first title\x07\x1B]7;file://host/a/folder\x1B\\\x1B[>1u",
    "plain text that is longer than one row of this terminal\r\n",
    "\x1B[1;4:3;38;2;10;20;30;48;5;7mcolors\x1B[m 한글 e\u{301} 🧑\u{200D}🚀 ❤\u{FE0F}\r\n",
    "\x1B]8;id=a;https://example.com/one\x1B\\linked\x1B]8;;\x1B\\ not linked\r\n",
    "\x1B]133;A\x1B\\$ run\r\n\x1B]133;C\x1B\\\x1B[?1h\x1B=\x1B[?2004h\x1B[?1004h",
    "\x1B[?2026hone picture\r\n\x1B[31mof two rows\x1B[m\r\n\x1B[?2026l",
    "\x1B]7501;state=working:id=a/b:app=claude-code:msg=7ZWc\x1B\\",
    "\x1B7\x1B[?1049h\x1B[>5u\x1B[>7u\x1B[2;4r\x1B[?6h\x1B[H\x1B[7mbetween the margins",
    "\r\n\r\n\r\n한 more than the margins hold\x1B[2;3H\x1B[2P\x1B[3@\x1B[L\x1B[M\x1B[m",
    "\x1B[?2026h\x1B[2J\x1B[Ha held picture\x1B[3;3Hof the alternate screen",
    "\x1B[?1000h\x1B[?1006h\x1B[c\x1B[6n\x1B[?u\x1BP$qm\x1B\\\x1B[?2026$p",
    "\x1B[?2026l\x1B[<u\x1B]7501;state=blocked:kind=question:id=a\x1B\\",
    "\x1B[?1049l\x1B)0\x0Elqqk\x0F\x1B[4habc\x08\x08de\x1B[4l\x1B[20G",
    "\x1B[?2026h\x1B[2;2Hheld on the main screen while rows leave it\r\n",
    "1\r\n2\r\n3\r\n4\r\n5\r\n6\r\n7\x1B]52;c;7ZWc\x1B\\\x07",
    "\x1B[?2026l\x1B[3g\x1B[5G\x1BH\r\tstop\x1B[5b\r\n",
    "\x1B[?7lwithout a wrap the last column is written over\x1B[?7h\r\n",
    "\x1B[38;5;200mthe line that goes on and on over the edge of the screen and ",
    "into the history, 한글도 넘친다 넘친다 넘친다 넘친다\x1B[48;5;3m\x1B[K\r\n",
    "\x1B[?2027l🧑\u{200D}🚀e\u{301}\x1B[?2027h\x1B[5 q\x1B[?25l\r\n",
    "\x1B]8;;https://example.com/two\x1B\\two\x1B]8;id=a;https://example.com/one\x1B\\one\r\n",
    "\x1B]133;D;0\x1B\\\x1B[S\x1B[T\x1B[2T\x1B[3S\x1BM\x1BD\x1BE",
    "\x1B[?2026h\x1B[?1049hinside\x1B]133;A\x1B\\\x1B[1;3H\x1B[X\x1B[1J",
    "\x1B[?2026l\x1B[?1049l\x1B[1;12Hlast\u{301}\u{302}\u{303}",
    "\x1B[2;3r\x1B[3;1Ha\r\nb\r\nc\r\nd\x1B[r\x1B[6;1H",
    "the end of the recording, which wraps once more\x1B[1",
];

type Part = (&'static str, &'static [u8]);

const NO_SAVED_CURSOR: [u8; 1] = [0];
const CURSOR_SAVED_IN_THE_FIRST_PLACE: [u8; 25] = {
    let mut saved = [0; 25];
    saved[0] = 1;
    saved
};
const STOPS_AT_EACH_8TH_COLUMN: [u8; 125] = {
    let mut stops = [1; 125];
    stops[0] = 0;
    stops
};

const ONE_LETTER: [Part; 45] = [
    ("form", &FORM),
    ("size", &[2, 0, 1, 0]),
    ("looks", &[0; 8]),
    ("links", &[0; 12]),
    ("history: numbering", &[0; 8]),
    ("history: number after the last row", &[0; 8]),
    ("history: goes on", &[0]),
    ("history: blocks", &[0; 5]),
    ("history: bytes before", &[0; 4]),
    ("history: places of lines", &[0; 4]),
    ("history: lines", &[0; 4]),
    ("main: prompt", &[0]),
    ("main: change", &[1, 0, 0, 0, 0, 0, 0, 0]),
    ("main: end of the row", &[0, 0]),
    ("main: cells", &[1, 0, b'a', 0, 0, 1, 0, 0]),
    ("main: links", &[0]),
    ("main: held", &[0]),
    ("main: saved", &NO_SAVED_CURSOR),
    ("main: keyboard", &[0; 4]),
    ("alternate: prompt and change", &[0; 9]),
    ("alternate: row", &[0; 5]),
    ("alternate: held", &[0]),
    ("alternate: saved", &NO_SAVED_CURSOR),
    ("alternate: keyboard", &[0; 4]),
    ("in use", &[0]),
    ("cursor", &[0, 0, 1, 0, 0, 0]),
    ("cursor left on the main screen", &[0; 6]),
    ("pen", &[0; 14]),
    ("sets", &[0; 3]),
    ("modes", &[1, 0, 0]),
    ("margins", &[0, 0, 1, 0]),
    ("tab stops", &STOPS_AT_EACH_8TH_COLUMN),
    ("last character", &[1, 1, 0, 0, 0, b'a', 0, 0, 0, 1, 0]),
    ("joining", &[0]),
    ("open link", &[0]),
    ("reader", &[0; 18]),
    ("input modes", &[0, 0, 0, 0, 1, 0, 0, 0]),
    ("look of the cursor", &[1, 0, 0]),
    ("last change", &[1, 0, 0, 0, 0, 0, 0, 0]),
    ("picture", &[0]),
    ("command, colors, replies, title and directory", &[0; 14]),
    ("copied text", &[0]),
    ("bell", &[0]),
    ("statuses", &[0; 12]),
    ("lacked memory", &[0]),
];

fn state_with_each(changed: &[(&str, &[u8])]) -> Vec<u8> {
    for (name, _) in changed {
        assert!(ONE_LETTER.iter().any(|(part, _)| part == name), "{name}");
    }
    ONE_LETTER
        .iter()
        .flat_map(|(part, usual)| {
            changed
                .iter()
                .find(|(name, _)| part == name)
                .map_or(*usual, |(_, bytes)| *bytes)
        })
        .copied()
        .collect()
}

fn state_with(name: &str, bytes: &[u8]) -> Vec<u8> {
    state_with_each(&[(name, bytes)])
}

fn state_with_places_for_lines(count: u32) -> Vec<u8> {
    state_with("history: places of lines", &count.to_le_bytes())
}

fn state_with_a_line_that_goes_on(text: &[u8]) -> Vec<u8> {
    let count_of_blocks = u8::try_from(text.len().div_ceil(BYTES_OF_A_BLOCK)).unwrap();
    let mut line = vec![1, 0, 0, 0, 2, 0, 0];
    line.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
    line.extend(text);
    state_with_each(&[
        (
            "history: number after the last row",
            &[1, 0, 0, 0, 0, 0, 0, 0],
        ),
        ("history: goes on", &[1]),
        ("history: blocks", &[1, count_of_blocks, 0, 0, 0]),
        ("history: places of lines", &[1, 0, 0, 0]),
        ("history: lines", &line),
    ])
}

fn bytes_of_the_history_after_a_row_left(state: &[u8]) -> Option<usize> {
    let mut terminal = match Terminal::read_the_state(state) {
        Ok(terminal) => terminal,
        Err(failure) => {
            assert_eq!(failure, Failure::StateNotRead);
            return None;
        }
    };
    terminal.take(b"\r\nb");
    Some(terminal.bytes_of_the_history())
}

fn state_of_one_letter() -> Vec<u8> {
    state_with("form", &FORM)
}

fn records(count: u8) -> Vec<u8> {
    let count_as_8_bytes = u64::from(count).to_le_bytes();
    let mut bytes = count_as_8_bytes.to_vec();
    bytes.extend(u32::from(count).to_le_bytes());
    for number in 1..=count {
        let id = format!("{number:03}");
        bytes.extend([3, 0, 0, 0]);
        bytes.extend(id.as_bytes());
        bytes.extend([0; 6]);
        bytes.push(1);
        bytes.extend(u64::from(number).to_le_bytes());
        bytes.extend(u64::from(number).to_le_bytes());
    }
    bytes
}

fn state_with_a_record_of(title: &str, message: &str) -> Vec<u8> {
    let mut bytes = vec![1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0];
    bytes.extend([0; 8]);
    for text in [title, message] {
        bytes.push(1);
        bytes.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
        bytes.extend(text.as_bytes());
    }
    bytes.push(1);
    bytes.extend([1, 0, 0, 0, 0, 0, 0, 0].repeat(2));
    state_with("statuses", &bytes)
}

fn table_of_one_link(id: &str, address: &str) -> Vec<u8> {
    let mut bytes = vec![0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0];
    for text in [id, address] {
        bytes.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
        bytes.extend(text.as_bytes());
    }
    bytes
}

fn is_refused(state: &[u8]) -> bool {
    matches!(Terminal::read_the_state(state), Err(Failure::StateNotRead))
}

fn read_back(terminal: &Terminal) -> Terminal {
    Terminal::read_the_state(&terminal.write_the_state().unwrap()).unwrap()
}

fn assert_that_both_answer_alike(first: &mut Terminal, second: &mut Terminal, place: usize) {
    assert_eq!(reading_of(first), reading_of(second), "{place}");
    assert_eq!(
        (
            first.take_the_replies(),
            first.take_the_copied_text(),
            first.take_the_bell()
        ),
        (
            second.take_the_replies(),
            second.take_the_copied_text(),
            second.take_the_bell()
        ),
        "{place}"
    );
}

#[test]
fn a_terminal_that_is_read_back_anywhere_in_a_recording_goes_on_as_the_one_that_was_written() {
    let recording = RECORDING.concat().into_bytes();
    assert!(recording.len() >= CUTS);
    for cut in (0..CUTS).map(|cut| cut * recording.len() / CUTS) {
        let (before, rest) = recording.split_at(cut);
        let mut written = terminal_of(20, 6);
        written.take(before);
        let mut read = read_back(&written);
        assert_eq!(reading_of(&written), reading_of(&read), "{cut}");
        for terminal in [&mut written, &mut read] {
            terminal.take(rest);
        }
        assert_that_both_answer_alike(&mut written, &mut read, cut);
        for terminal in [&mut written, &mut read] {
            terminal
                .change_the_size(Size {
                    columns: 13,
                    rows: 8,
                })
                .unwrap();
            terminal.take(b"H\x1B[6n\r\nafter the change\x1B[0m\r\n");
        }
        assert_that_both_answer_alike(&mut written, &mut read, cut);
    }
}

#[test]
fn a_full_history_that_is_read_back_lets_the_same_lines_go() {
    let lines = (0..9_000)
        .map(|line| {
            format!(
                "\x1B[38;5;{}m{line} {}\r\n",
                line % 256,
                "x".repeat(line % 700)
            )
        })
        .collect::<Vec<_>>()
        .concat();
    let mut written = after((80, 4), &lines);
    let mut read = read_back(&written);
    for terminal in [&mut written, &mut read] {
        terminal.take(lines.as_bytes());
    }
    assert_that_both_answer_alike(&mut written, &mut read, 0);
}

#[test]
fn each_state_begins_with_the_version_of_the_form() {
    let used = after((40, 9), &RECORDING.concat());
    for terminal in [terminal_of(2, 1), used] {
        assert_eq!(terminal.write_the_state().unwrap()[..4], FORM);
    }
}

#[test]
fn the_first_form_is_read_and_is_what_is_written() {
    let state = state_of_one_letter();
    let terminal = Terminal::read_the_state(&state).unwrap();
    assert_eq!(row_of(&terminal, 1), "a");
    let written = after((2, 1), "a");
    assert_eq!(reading_of(&terminal), reading_of(&written));
    assert_eq!(written.write_the_state().unwrap(), state);
}

#[test]
fn a_saved_cursor_is_written_and_read_as_saved_in_the_first_place_too() {
    let state = state_with("main: saved", &CURSOR_SAVED_IN_THE_FIRST_PLACE);
    let mut terminal = Terminal::read_the_state(&state).unwrap();
    assert_eq!(terminal.write_the_state().unwrap(), state);
    terminal.take(b"\x1B[?1048$p");
    assert_eq!(terminal.take_the_replies(), b"\x1B[?1048;1$y");
}

#[test]
fn a_prompt_that_scrolled_up_by_more_rows_than_stood_above_it_is_read_back() {
    let mut written = after((10, 6), "\n\n\n\x1B]133;A\x1B\\$ \x1B[5S");
    let mut read = read_back(&written);
    assert_eq!(reading_of(&written), reading_of(&read));
    for terminal in [&mut written, &mut read] {
        terminal
            .change_the_size(Size {
                columns: 12,
                rows: 6,
            })
            .unwrap();
    }
    assert_eq!(reading_of(&written), reading_of(&read));
}

#[test]
fn a_prompt_with_rows_in_the_history_and_a_gap_with_a_look_are_read_back() {
    for text in [
        "\x1B]133;A\x1B\\abcdefghijklm",
        "\x1B[4mabcd한\x1B[m\r\x1B[2K",
        "\x1B[4;44mabcd한\x1B[m\r\x1B[2K",
    ] {
        let mut written = after((5, 1), text);
        let mut read = read_back(&written);
        assert_eq!(reading_of(&written), reading_of(&read), "{text:?}");
        for terminal in [&mut written, &mut read] {
            terminal
                .change_the_size(Size {
                    columns: 7,
                    rows: 4,
                })
                .unwrap();
        }
        assert_eq!(reading_of(&written), reading_of(&read), "{text:?}");
    }
}

#[test]
fn a_later_form_is_refused() {
    assert!(is_refused(&state_with("form", &[2, 0, 0, 0])));
}

#[test]
fn a_state_that_is_cut_off_is_refused_at_each_byte() {
    let used = after((20, 6), &RECORDING.concat())
        .write_the_state()
        .unwrap();
    for state in [state_of_one_letter(), used] {
        for end in 0..state.len() {
            assert!(is_refused(&state[..end]), "{end}");
        }
    }
}

#[test]
fn a_state_with_bytes_behind_its_end_is_refused() {
    let mut state = state_of_one_letter();
    state.push(0);
    assert!(is_refused(&state));
}

#[test]
fn a_state_that_breaks_a_rule_is_refused() {
    for (name, bytes) in [
        ("size", &[0xE9, 3, 1, 0][..]),
        ("cursor", &[0, 0, 2, 0, 0, 0]),
        ("cursor", &[1, 0, 0, 0, 0, 0]),
        ("cursor", &[0, 0, 0, 0, 2, 0]),
        ("margins", &[1, 0, 0, 0]),
        ("margins", &[0, 0, 2, 0]),
        ("main: cells", &[1, 0, 0x5C, 0xD5, 0, 2, 0, 0]),
        ("main: cells", &[1, 0, 0, 0, 0, 3, 0, 0]),
        ("main: cells", &[1, 0, 0x1B, 0, 0, 1, 0, 0]),
        ("main: cells", &[1, 0, b'a', 0, 0, 1, 1, 0]),
        ("main: change", &[2, 0, 0, 0, 0, 0, 0, 0]),
        ("main: held", &[1, 0]),
        ("history: goes on", &[1]),
        ("open link", &[1, 1, 0, 0, 0, 0, 0, 0, 0]),
        ("modes", &[2, 0, 0]),
    ] {
        assert!(is_refused(&state_with(name, bytes)), "{name} {bytes:?}");
    }
}

#[test]
fn a_state_with_a_control_character_in_a_link_is_refused() {
    let state_with_the_link =
        |id: &str, address: &str| state_with("links", &table_of_one_link(id, address));
    assert!(!is_refused(&state_with_the_link("1", "https://a")));
    for control in ['\u{1}', '\u{7F}', '\u{85}'] {
        let id = format!("1{control}");
        assert!(is_refused(&state_with_the_link(&id, "https://a")), "{id:?}");
        let address = format!("https://a{control}");
        assert!(
            is_refused(&state_with_the_link("1", &address)),
            "{address:?}"
        );
    }
}

#[test]
fn a_state_has_at_most_64_records() {
    let read = Terminal::read_the_state(&state_with("statuses", &records(64))).unwrap();
    assert_eq!(read.status_records().len(), MOST_RECORDS);
    assert!(is_refused(&state_with("statuses", &records(65))));
}

#[test]
fn a_state_with_a_longer_title_or_message_than_a_report_can_send_is_refused() {
    let base64_of_the_title = "YWFh".repeat(256 / 4);
    let base64_of_the_message = "YWFh".repeat(2_732 / 4);
    let sent = after(
        (2, 1),
        &format!(
            "\x1B]7501;state=idle:title={base64_of_the_title}:msg={base64_of_the_message}\x1B\\"
        ),
    );
    let record = &sent.status_records()[0];
    let (title, message) = (record.title().unwrap(), record.message().unwrap());
    let longer_title = format!("{title}a");
    let longer_message = format!("{message}a");
    let are_refused = [
        (title, message),
        (&longer_title, message),
        (title, &longer_message),
    ]
    .map(|(title, message)| is_refused(&state_with_a_record_of(title, message)));
    assert_eq!(are_refused, [false, true, true]);
}

#[test]
fn a_state_with_a_longer_copied_text_than_a_program_can_send_is_refused() {
    let are_refused = [1_000_000_u32, 1_000_001].map(|count| {
        let mut bytes = vec![1];
        bytes.extend(count.to_le_bytes());
        bytes.extend((0..count).map(|_| b'a'));
        is_refused(&state_with("copied text", &bytes))
    });
    assert_eq!(are_refused, [false, true]);
}

#[test]
fn a_state_with_places_for_more_lines_than_the_history_reserves_is_refused() {
    let state = state_with_places_for_lines(MOST_PLACES_THAT_FIT_INTO_THE_BYTES);
    assert_eq!(bytes_of_the_history_after_a_row_left(&state), None);
}

#[test]
fn a_state_with_places_for_every_line_of_the_history_is_read() {
    let state = state_with_places_for_lines(u32::try_from(MOST_LINES).unwrap());
    let bytes = bytes_of_the_history_after_a_row_left(&state).unwrap();
    assert!(bytes <= MOST_BYTES_OF_THE_HISTORY, "{bytes}");
}

#[test]
fn a_state_with_a_line_of_more_bytes_than_its_cells_take_is_refused() {
    let mut text = vec![GAP; MOST_BLOCKS_THAT_FIT_INTO_THE_BYTES * BYTES_OF_A_BLOCK - 2];
    text.extend(b"xy");
    let state = state_with_a_line_that_goes_on(&text);
    assert_eq!(bytes_of_the_history_after_a_row_left(&state), None);
}

#[test]
fn a_line_that_goes_on_and_takes_the_most_bytes_for_each_cell_is_read_back() {
    let marks = "\u{E0100}".repeat(15);
    let cells = (0..64).map(|number| {
        format!("\x1B[38;5;{number}m\x1B]8;;https://a/{number}\x1B\\\u{1F468}{marks}")
    });
    let written = after((3, 1), &cells.collect::<String>());
    assert_eq!(written.count_of_lines_of_the_history(), 1);
    assert_eq!(reading_of(&written), reading_of(&read_back(&written)));
}

fn assert_that_the_conditions_hold(terminal: &Terminal, place: usize) {
    let Size { columns, rows } = terminal.size();
    let cursor = terminal.cursor();
    assert!(cursor.row < rows && cursor.column < columns, "{place}");
    let history = terminal
        .rows_of_the_history(0, terminal.count_of_rows_of_the_history())
        .unwrap();
    for row in (0..rows)
        .filter_map(|row| terminal.row(row))
        .chain(&history)
    {
        let kinds: Vec<Kind> = row.cells().iter().map(|cell| cell.kind()).collect();
        assert_eq!(kinds.len(), usize::from(columns), "{place}");
        for (column, kind) in kinds.iter().enumerate() {
            let is_first = *kind == Kind::FirstOfTwo;
            assert_eq!(
                is_first,
                kinds.get(column + 1) == Some(&Kind::SecondOfTwo),
                "{place}"
            );
        }
        assert_ne!(kinds.first(), Some(&Kind::SecondOfTwo), "{place}");
    }
    assert!(terminal.status_records().len() <= MOST_RECORDS, "{place}");
    assert!(
        terminal.count_of_lines_of_the_history() <= MOST_LINES,
        "{place}"
    );
    assert!(
        terminal.bytes_of_the_history() <= MOST_BYTES_OF_THE_HISTORY,
        "{place}"
    );
}

#[test]
fn a_damaged_state_is_refused_or_gives_a_terminal_that_keeps_every_rule() {
    let recording = RECORDING.concat();
    let held = format!("{recording}\x1B[m\x1B[?2026hheld한\r\n");
    let state = after((12, 4), &held).write_the_state().unwrap();
    for place in 0..state.len() {
        for change in [0x01, 0x80, 0xFF] {
            let mut damaged = state.clone();
            damaged[place] ^= change;
            match Terminal::read_the_state(&damaged) {
                Ok(mut terminal) => {
                    assert_that_the_conditions_hold(&terminal, place);
                    terminal.take(recording.as_bytes());
                    terminal
                        .change_the_size(Size {
                            columns: 7,
                            rows: 5,
                        })
                        .unwrap();
                    terminal.take(recording.as_bytes());
                    assert_that_the_conditions_hold(&terminal, place);
                }
                Err(failure) => assert_eq!(failure, Failure::StateNotRead, "{place}"),
            }
        }
    }
}
