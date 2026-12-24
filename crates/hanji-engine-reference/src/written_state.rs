use std::time::{Duration, Instant};

use hanji_engine::terminal::{Size, Terminal};

use crate::failure::Failure;
use crate::measuring::{BYTES_OF_A_BLOCK, Measured};
use crate::recordings::{self, Program, folder_of_the_recordings, recordings_in};

const PASSES: usize = 7;
const TERMINALS_OF_A_HANDOVER: u32 = 128;
const BYTES_BETWEEN_TWO_LOOKS: usize = 4_096;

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

const CHARACTERS_IN_NEW_LOOKS: usize = 80_000;
const RECORDS: usize = 64;
const QUERIES: usize = 20_000;
const BYTES_OF_A_TITLE: usize = 1_024;
const GROUPS_OF_A_MESSAGE: usize = 600;
const GROUPS_OF_A_COPIED_TEXT: usize = 333_000;
const GROUPS_OF_AN_OPEN_STRING: usize = 349_000;
const FILLS_OF_A_ROW: usize = 3;
const FURTHER_POINTS: usize = 15;

struct Subject {
    name: String,
    terminal: Terminal,
    ceiling: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Times {
    best: Duration,
    worst: Duration,
}

impl Times {
    fn new() -> Self {
        Self {
            best: Duration::MAX,
            worst: Duration::ZERO,
        }
    }

    fn add(&mut self, time: Duration) {
        self.best = self.best.min(time);
        self.worst = self.worst.max(time);
    }

    fn of_a_handover(self) -> Duration {
        self.worst.saturating_mul(TERMINALS_OF_A_HANDOVER)
    }
}

pub fn measure_the_written_state() -> Result<Measured, Failure> {
    let mut measured = Measured {
        text: String::new(),
        holds: true,
    };
    let recordings = recordings_in(&folder_of_the_recordings())?;
    let recording = recordings.iter().find(|recording| {
        recording.told.program == Program::ClaudeCode
            && recording.told.screen == recordings::Screen::Main
            && recording.told.size() == WIDE
    });
    if let Some(recording) = recording {
        let subject = Subject {
            name: format!("a full history of {}", recording.name),
            terminal: terminal_with_a_full_history(&recording.output)?,
            ceiling: CEILING_OF_WIDE,
        };
        measure_into(&mut measured, &subject)?;
    } else {
        let missing =
            Failure::RecordingMissing("Claude Code on the main screen at 200 by 50".to_owned());
        let line = format!("{missing}\n");
        measured.text.push_str(&line);
        measured.holds = false;
    }
    for (size, ceiling) in [(WIDE, CEILING_OF_WIDE), (LARGEST, CEILING_OF_LARGEST)] {
        let subject = Subject {
            name: format!(
                "output made to cost memory at {} by {}",
                size.columns, size.rows
            ),
            terminal: terminal_near_its_ceiling(size)?,
            ceiling,
        };
        measure_into(&mut measured, &subject)?;
    }
    Ok(measured)
}

fn measure_into(measured: &mut Measured, subject: &Subject) -> Result<(), Failure> {
    let mut writing = Times::new();
    let mut reading = Times::new();
    let mut bytes = 0;
    for _ in 0..PASSES {
        let start = Instant::now();
        let state = subject
            .terminal
            .write_the_state()
            .map_err(Failure::Engine)?;
        writing.add(start.elapsed());
        bytes = state.len();
        let start = Instant::now();
        let read = Terminal::read_the_state(&state).map_err(Failure::Engine)?;
        reading.add(start.elapsed());
        drop(read);
    }
    let line = format!(
        "{}: {bytes} bytes of at most {}; written in {:?} to {:?} and read in {:?} to {:?}; {TERMINALS_OF_A_HANDOVER} of them at the longest: written in {:?} and read in {:?}\n",
        subject.name,
        subject.ceiling,
        writing.best,
        writing.worst,
        reading.best,
        reading.worst,
        writing.of_a_handover(),
        reading.of_a_handover(),
    );
    measured.text.push_str(&line);
    measured.holds &= bytes <= subject.ceiling;
    Ok(())
}

fn terminal_with_a_full_history(output: &[u8]) -> Result<Terminal, Failure> {
    let mut terminal = Terminal::new(WIDE).map_err(Failure::Engine)?;
    let mut most_rows = 0;
    let mut repetitions_without_growth = 0;
    let mut oldest_before = oldest_row_of(&terminal)?;
    while repetitions_without_growth < WIDE.rows {
        let rows_before = most_rows;
        for part in output.chunks(BYTES_BETWEEN_TWO_LOOKS) {
            terminal.take(part);
            let oldest_now = oldest_row_of(&terminal)?;
            if oldest_now.numbering == oldest_before.numbering
                && oldest_now.number > oldest_before.number
            {
                return Ok(terminal);
            }
            oldest_before = oldest_now;
            most_rows = most_rows.max(terminal.count_of_rows_of_the_history());
        }
        if most_rows == rows_before {
            repetitions_without_growth += 1;
        } else {
            repetitions_without_growth = 0;
        }
    }
    Err(Failure::HistoryStoppedGrowing { rows: most_rows })
}

struct OldestRow {
    numbering: u64,
    number: u64,
}

fn oldest_row_of(terminal: &Terminal) -> Result<OldestRow, Failure> {
    let numbering = terminal
        .read_the_screen(None)
        .map_err(Failure::Engine)?
        .numbering;
    let history = terminal
        .read_the_history(numbering, &(0..0))
        .map_err(Failure::Engine)?;
    Ok(OldestRow {
        numbering: numbering.0,
        number: history.number_of_the_oldest_row,
    })
}

fn terminal_near_its_ceiling(size: Size) -> Result<Terminal, Failure> {
    let mut terminal = Terminal::new(size).map_err(Failure::Engine)?;
    let screen_of_long_characters = screen_of_long_characters(size);
    for output in [
        &characters_in_new_looks(),
        &what_waits_and_is_told(),
        &screen_of_long_characters,
        "\x1B[?1049h",
        &screen_of_long_characters,
        "\x1B[?2026h",
        &screen_of_long_characters,
        "\x1B]52;c;",
        &"YWFh".repeat(GROUPS_OF_AN_OPEN_STRING),
    ] {
        for block in output.as_bytes().chunks(BYTES_OF_A_BLOCK) {
            terminal.take(block);
        }
    }
    Ok(terminal)
}

fn long_character() -> String {
    format!("e{}", "\u{301}".repeat(FURTHER_POINTS))
}

fn characters_in_new_looks() -> String {
    let address = "a".repeat(200);
    let character = long_character();
    (0..CHARACTERS_IN_NEW_LOOKS)
        .map(|number| {
            let [blue, green, red, ..] = number.to_le_bytes();
            format!(
                "\x1B[38;2;{red};{green};{blue}m\x1B]8;id={number};https://example.com/{number}/{address}\x1B\\{character}"
            )
        })
        .collect::<Vec<_>>()
        .concat()
}

fn what_waits_and_is_told() -> String {
    let message = "YWFh".repeat(GROUPS_OF_A_MESSAGE);
    let records = (0..RECORDS)
        .map(|number| format!("\x1B]7501;state=working:id={number}:msg={message}\x1B\\"))
        .collect::<Vec<_>>()
        .concat();
    [
        records,
        format!("\x1B]2;{}\x1B\\", "t".repeat(BYTES_OF_A_TITLE)),
        format!("\x1B]52;c;{}\x1B\\", "YWFh".repeat(GROUPS_OF_A_COPIED_TEXT)),
        "\x1B[c".repeat(QUERIES),
    ]
    .concat()
}

fn screen_of_long_characters(size: Size) -> String {
    format!("{}\x1B[999b", long_character()).repeat(usize::from(size.rows) * FILLS_OF_A_ROW)
}

#[cfg(test)]
mod tests {
    use super::{
        CEILING_OF_WIDE, Subject, WIDE, measure_into, terminal_near_its_ceiling,
        terminal_with_a_full_history,
    };
    use crate::failure::Failure;
    use crate::measuring::Measured;

    #[test]
    fn a_history_is_full_when_it_lets_a_line_go() {
        let terminal = terminal_with_a_full_history(b"x\r\n").unwrap();
        assert_eq!(terminal.count_of_lines_of_the_history(), 10_000);
    }

    #[test]
    fn output_that_fills_no_history_is_refused() {
        assert!(matches!(
            terminal_with_a_full_history(b"x\r"),
            Err(Failure::HistoryStoppedGrowing { rows: 0 })
        ));
    }

    #[test]
    fn a_state_above_the_ceiling_does_not_hold() {
        for (ceiling, holds) in [(CEILING_OF_WIDE, true), (1_000, false)] {
            let subject = Subject {
                name: "a state".to_owned(),
                terminal: terminal_near_its_ceiling(WIDE).unwrap(),
                ceiling,
            };
            let mut measured = Measured {
                text: String::new(),
                holds: true,
            };
            measure_into(&mut measured, &subject).unwrap();
            assert_eq!(measured.holds, holds, "{}", measured.text);
        }
    }
}
