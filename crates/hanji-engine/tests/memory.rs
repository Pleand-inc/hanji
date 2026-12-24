#![cfg(test)]

#[path = "terminal/readings.rs"]
mod readings;

use std::alloc::System;
use std::fmt::Debug;

use cap::Cap;
use hanji_engine::terminal::{Failure, Look, Row, Size, Terminal};
use readings::{Reading, WrittenRow, reading_of};

#[global_allocator]
static SYSTEM: Cap<System> = Cap::new(System, usize::MAX);

const SMALL: Size = Size {
    columns: 20,
    rows: 6,
};
const WIDE: Size = Size {
    columns: 200,
    rows: 50,
};
const LARGEST: Size = Size {
    columns: 1_000,
    rows: 500,
};
const CEILING_OF_WIDE: usize = 16_777_216;
const CEILING_OF_LARGEST: usize = 201_326_592;
const BYTES_OF_A_PART: usize = 65_536;
const BYTES_OF_A_KIND: usize = 100_000_000;
const STEP_OF_THE_ROOM: usize = 8;
const ROOM_THAT_GROWS_BY_ONE_BYTE: usize = 256;

const TOLD_AND_SET: &str = concat!(
    "\x1B]2;a title\x07\x1B]7;file://host/folder\x1B\\\x1B[?2004h\x1B[>1u\x1B[5 q",
    "\x1B]7501;state=working:id=a:msg=7ZWc\x1B\\"
);

const RECORDING: &str = concat!(
    "\x1B]0;a title\x07\x1B[31mred\x1B[m e\u{301} ❤\u{FE0F} 🧑\u{200D}🚀 한\r\n",
    "\x1B]8;id=a;https://example.com\x1B\\link\x1B]8;;\x1B\\\r\n",
    "\x1B]7501;state=working:id=a:msg=7ZWc\x1B\\\x1B[c",
    "\x1B[?2026hin a picture\r\n\x1B[42m\x1B[K\x1B[m\r\n1\r\n2\r\n3\r\n4\x1B[?2026l\r\n",
    "\x1B]7;file://host/folder\x1B\\\x1B]52;c;7ZWc\x1B\\",
    "a line that goes on over the edge of the screen\r\n",
    "\x1B[?1049h\x1B[?2026h\x1B[45malternate\x1B[2J\x1B[?2026l\x1B[?1049l\x1B[mend"
);

fn with_room_for<Answer>(bytes: usize, call: impl FnOnce() -> Answer) -> Answer {
    SYSTEM.set_limit(SYSTEM.allocated() + bytes).unwrap();
    let answer = call();
    SYSTEM.set_limit(usize::MAX).unwrap();
    answer
}

fn after(size: Size, text: &str) -> Terminal {
    let mut terminal = Terminal::new(size).unwrap();
    terminal.take(text.as_bytes());
    terminal
}

fn text_of(row: &WrittenRow) -> String {
    row.cells
        .iter()
        .flat_map(|cell| cell.points.as_slice())
        .collect()
}

fn first_points_in(rows: &[WrittenRow]) -> Vec<Vec<Option<char>>> {
    rows.iter()
        .map(|row| {
            row.cells
                .iter()
                .map(|cell| cell.points.as_slice().first().copied())
                .collect()
        })
        .collect()
}

fn lacks_memory<Answer: Debug>(answer: &Result<Answer, Failure>) -> bool {
    matches!(answer, Err(Failure::NoMemory(_)))
}

fn a_new_terminal_without_memory_is_refused() {
    let refused = with_room_for(0, || Terminal::new(WIDE));
    assert!(lacks_memory(&refused));
}

fn a_change_of_the_size_without_memory_leaves_the_terminal_as_it_was() {
    let mut terminal = after(SMALL, RECORDING);
    let before = reading_of(&terminal);
    let refused = with_room_for(0, || terminal.change_the_size(WIDE));
    assert!(lacks_memory(&refused));
    assert_eq!(reading_of(&terminal), before);
}

fn numbered_lines(first: usize, last: usize) -> String {
    (first..=last)
        .map(|line| format!("{line:0130}\r\n"))
        .collect::<Vec<_>>()
        .concat()
}

fn the_history_makes_room_for_new_lines() {
    let mut terminal = after(WIDE, &numbered_lines(1, 1_049));
    assert_eq!(terminal.count_of_lines_of_the_history(), 1_000);
    let more = numbered_lines(1_050, 1_149);
    with_room_for(0, || terminal.take(more.as_bytes()));
    let Reading {
        history,
        present_rows,
        ..
    } = reading_of(&terminal);
    let numbers: Vec<usize> = history
        .iter()
        .chain(&present_rows)
        .filter_map(|row| text_of(row).parse().ok())
        .collect();
    let oldest = 1_150 - numbers.len();
    assert!(oldest > 1);
    assert!(numbers.len() > 100);
    assert_eq!(numbers, (oldest..1_150).collect::<Vec<_>>());
    assert!(terminal.lacked_memory());
}

fn after_the_recording_with(
    place: usize,
    take_the_byte: impl FnOnce(&mut Terminal, &[u8]),
) -> Terminal {
    let (before, rest) = RECORDING.as_bytes().split_at(place);
    let (byte, rest) = rest.split_at(1);
    let mut terminal = Terminal::new(SMALL).unwrap();
    terminal.take(before);
    take_the_byte(&mut terminal, byte);
    terminal.take(rest);
    terminal
}

fn next_room_after(room: usize) -> usize {
    if room < ROOM_THAT_GROWS_BY_ONE_BYTE {
        room + 1
    } else {
        room + STEP_OF_THE_ROOM
    }
}

fn each_request_for_memory_of_a_recording_fails_first_in_turn() {
    for place in 0..RECORDING.len() {
        let mut usual = after_the_recording_with(place, Terminal::take);
        assert!(!usual.take_the_lack_of_memory());
        let usual = reading_of(&usual);
        let first_points = first_points_in(&usual.present_rows);
        let mut room = 0;
        loop {
            let mut lacking = after_the_recording_with(place, |terminal, byte| {
                with_room_for(room, || terminal.take(byte));
            });
            let is_told = lacking.take_the_lack_of_memory();
            let lacking = reading_of(&lacking);
            assert_eq!(
                first_points_in(&lacking.present_rows),
                first_points,
                "{place} {room}"
            );
            if !is_told {
                assert_eq!(lacking, usual, "{place} {room}");
                break;
            }
            room = next_room_after(room);
        }
    }
}

fn without_memory_is_as_with(before: &str, sent: &str, what_is_left_of_it: &str) -> Reading {
    let standing = format!("{TOLD_AND_SET}{before}");
    let mut lacking = after(SMALL, &standing);
    let mut usual = after(SMALL, &standing);
    with_room_for(0, || lacking.take(sent.as_bytes()));
    usual.take(what_is_left_of_it.as_bytes());
    assert!(lacking.take_the_lack_of_memory(), "{sent:?}");
    assert!(!usual.take_the_lack_of_memory(), "{sent:?}");
    let reading = reading_of(&lacking);
    assert_eq!(reading, reading_of(&usual), "{sent:?}");
    reading
}

fn what_needed_the_memory_is_dropped_and_no_more() {
    let six_rows = "1\r\n2\r\n3\r\n4\r\n5\r\n6";
    let row = without_memory_is_as_with(six_rows, "\r\n7", "\r\n7\x1B[3J");
    assert_eq!(row.history, []);
    assert_eq!(row.present_rows.first().map(text_of), Some("2".to_owned()));

    let look = without_memory_is_as_with("", "\x1B[31ma", "a");
    assert_eq!(look.present_rows[0].cells[0].look, Look::default());

    let old_title = "\x1B]2;old\x07";
    let title = without_memory_is_as_with(old_title, "\x1B]2;new\x07", old_title);
    assert!(title.told.contains("\"old\""));

    let picture = without_memory_is_as_with("", "\x1B[?2026hx", "x");
    assert_eq!(text_of(&picture.screen[0]), "x");

    let mark = without_memory_is_as_with("", "e\u{301}", "e");
    assert_eq!(text_of(&mark.present_rows[0]), "e");
}

fn a_read_without_memory_gives_an_error_and_changes_nothing() {
    let terminal = after(SMALL, RECORDING);
    let before = reading_of(&terminal);
    let numbering = terminal.read_the_screen(None).unwrap().numbering;
    assert!(terminal.count_of_rows_of_the_history() > 0);
    assert!(lacks_memory(&with_room_for(0, || {
        terminal.read_the_screen(None)
    })));
    assert!(lacks_memory(&with_room_for(0, || {
        terminal.read_the_history(numbering, &(0..u64::MAX))
    })));
    assert!(lacks_memory(&with_room_for(0, || {
        terminal.write_the_state()
    })));
    assert_eq!(reading_of(&terminal), before);
}

fn a_state_is_not_read_without_memory() {
    let state = after(SMALL, RECORDING).write_the_state().unwrap();
    let refused = with_room_for(0, || Terminal::read_the_state(&state));
    assert!(lacks_memory(&refused));
    assert!(Terminal::read_the_state(&state).is_ok());
}

fn ask_with_more_and_more_room<Answer: Debug>(ask: impl Fn() -> Result<Answer, Failure>) {
    let mut room = 0;
    loop {
        let answer = with_room_for(room, &ask);
        if answer.is_ok() {
            break;
        }
        assert!(lacks_memory(&answer), "{room}");
        room += STEP_OF_THE_ROOM;
    }
    assert!(room > 0);
}

fn each_call_gives_its_result_or_an_error_wherever_the_memory_ends() {
    let terminal = after(SMALL, RECORDING);
    let numbering = terminal.read_the_screen(None).unwrap().numbering;
    let state = terminal.write_the_state().unwrap();
    ask_with_more_and_more_room(|| terminal.read_the_screen(None));
    ask_with_more_and_more_room(|| terminal.read_the_history(numbering, &(0..u64::MAX)));
    ask_with_more_and_more_room(|| -> Result<Vec<Row>, Failure> {
        terminal.rows_of_the_history(0, usize::MAX)
    });
    ask_with_more_and_more_room(|| terminal.write_the_state());
    ask_with_more_and_more_room(|| Terminal::read_the_state(&state));
}

type Kind = fn(usize) -> String;

const KINDS: [Kind; 6] = [
    |_| "x".repeat(1_000),
    |_| format!("e{}", "\u{301}".repeat(15)),
    |number| {
        let [blue, green, red, ..] = number.to_le_bytes();
        format!("\x1B[38;2;{red};{green};{blue}mx")
    },
    |number| {
        format!(
            "\x1B]8;id={number};https://example.com/{number}/{}\x1B\\x",
            "a".repeat(number % 300)
        )
    },
    |number| {
        format!(
            "\x1B]7501;state=working:id={number}:msg={}\x1B\\",
            "YWFh".repeat(600)
        )
    },
    |number| format!("\x1B\\\x1B]52;c;{}", "YWFh".repeat(349_000 + number % 100)),
];

const ROWS_FULL_OF_POINTS: Kind = |_| format!("e{}\x1B[999b", "\u{301}".repeat(15));

struct Measured {
    terminal: Terminal,
    held_by_others: usize,
    ceiling: usize,
}

impl Measured {
    fn new(size: Size, ceiling: usize) -> Self {
        let held_by_others = SYSTEM.allocated();
        Self {
            terminal: Terminal::new(size).unwrap(),
            held_by_others,
            ceiling,
        }
    }

    fn take(&mut self, part: &str) {
        SYSTEM
            .set_limit(self.held_by_others + part.len() + self.ceiling)
            .unwrap();
        self.terminal.take(part.as_bytes());
        SYSTEM.set_limit(usize::MAX).unwrap();
        assert!(!self.terminal.lacked_memory());
        drop(self.terminal.take_the_replies());
    }

    fn take_a_kind(&mut self, kind: Kind, bytes: usize) {
        let mut taken = 0;
        let mut number = 0;
        while taken < bytes {
            let mut part = String::new();
            while part.len() < BYTES_OF_A_PART {
                part.push_str(&kind(number));
                number += 1;
            }
            part.shrink_to_fit();
            taken += part.len();
            self.take(&part);
        }
    }

    fn change_the_size(&mut self, size: Size) {
        SYSTEM
            .set_limit(self.held_by_others + self.ceiling)
            .unwrap();
        let changed = self.terminal.change_the_size(size);
        SYSTEM.set_limit(usize::MAX).unwrap();
        assert_eq!(changed, Ok(()));
        assert!(!self.terminal.lacked_memory());
    }

    fn assert_that_the_state_is_below_the_ceiling(&self) {
        assert!(self.terminal.write_the_state().unwrap().len() <= self.ceiling);
    }
}

fn a_wide_terminal_and_its_state_stay_below_their_ceiling() {
    let mut measured = Measured::new(WIDE, CEILING_OF_WIDE);
    for kind in KINDS {
        measured.take_a_kind(kind, BYTES_OF_A_KIND);
        measured.assert_that_the_state_is_below_the_ceiling();
    }
    measured.take("\x1B\\");
    measured.take_a_kind(ROWS_FULL_OF_POINTS, BYTES_OF_A_PART);
    measured.take("\x1B[?2026h");
    measured.take_a_kind(ROWS_FULL_OF_POINTS, BYTES_OF_A_PART);
    measured.change_the_size(Size {
        columns: 199,
        rows: 50,
    });
    measured.assert_that_the_state_is_below_the_ceiling();
}

fn the_largest_terminal_and_its_state_stay_below_their_ceiling() {
    let mut measured = Measured::new(LARGEST, CEILING_OF_LARGEST);
    for screen in ["\x1B[?1049l", "\x1B[?1049h"] {
        measured.take(screen);
        for kind in KINDS {
            measured.take_a_kind(kind, BYTES_OF_A_KIND);
            measured.assert_that_the_state_is_below_the_ceiling();
        }
        measured.take("\x1B\\");
        measured.take_a_kind(ROWS_FULL_OF_POINTS, BYTES_OF_A_PART);
        measured.assert_that_the_state_is_below_the_ceiling();
    }
    measured.take("\x1B[?2026h");
    measured.take_a_kind(ROWS_FULL_OF_POINTS, BYTES_OF_A_PART);
    measured.assert_that_the_state_is_below_the_ceiling();
    measured.change_the_size(Size {
        columns: 999,
        rows: 500,
    });
}

#[test]
fn a_terminal_lives_with_the_memory_that_it_is_given() {
    a_new_terminal_without_memory_is_refused();
    a_change_of_the_size_without_memory_leaves_the_terminal_as_it_was();
    the_history_makes_room_for_new_lines();
    each_request_for_memory_of_a_recording_fails_first_in_turn();
    what_needed_the_memory_is_dropped_and_no_more();
    a_read_without_memory_gives_an_error_and_changes_nothing();
    a_state_is_not_read_without_memory();
    each_call_gives_its_result_or_an_error_wherever_the_memory_ends();
    a_wide_terminal_and_its_state_stay_below_their_ceiling();
    the_largest_terminal_and_its_state_stay_below_their_ceiling();
}
