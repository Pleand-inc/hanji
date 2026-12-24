use std::env;
use std::path::Path;
use std::process::{self, Command};

use hanji_engine::terminal::{Size, Terminal};

use crate::failure::Failure;
use crate::measuring::{Measured, Screen, Taker, repeated_to};
use crate::recordings::{self, Recording, folder_of_the_recordings, recordings_in};

const TERMINALS: usize = 20;
const SIZE: Size = Size {
    columns: 200,
    rows: 50,
};
const ROWS_THAT_ARE_SAVED: usize = 10_000;
const BYTES_BETWEEN_TWO_LOOKS: usize = 4_096;
const FOOTPRINT: &str = "/usr/bin/footprint";
const WORD_BEFORE_THE_FOOTPRINT: &str = "Footprint: ";
const ENGINE: &str = "engine";
const REFERENCE: &str = "reference";
const USAGE: &str = "memory, or memory <engine or reference> <recording> <bytes>";

pub fn measure_the_memory(arguments: &[String]) -> Result<Measured, Failure> {
    match arguments {
        [] => compare_the_memory(),
        [taker, name, count] => measure_one(taker, name, count),
        _ => Err(Failure::UnknownArguments(USAGE.to_owned())),
    }
}

fn compare_the_memory() -> Result<Measured, Failure> {
    let recordings = recordings_in(&folder_of_the_recordings())?
        .into_iter()
        .filter(|recording| {
            recording.told.screen == recordings::Screen::Main && recording.told.size() == SIZE
        })
        .collect::<Vec<_>>();
    if recordings.is_empty() {
        return Err(Failure::RecordingMissing(
            "a program on the main screen at 200 by 50".to_owned(),
        ));
    }
    let mut measured = Measured {
        text: String::new(),
        holds: true,
    };
    for recording in recordings {
        let count = bytes_until_the_rows_are_saved(&recording.output)?;
        let of_the_engine = measure_in_a_process(ENGINE, &recording, count)?;
        let of_the_reference = measure_in_a_process(REFERENCE, &recording, count)?;
        measured.holds &= of_the_engine <= of_the_reference;
        let line = format!(
            "{}: {TERMINALS} histories of the engine take {of_the_engine} bytes, those of the reference {of_the_reference}\n",
            recording.name
        );
        measured.text.push_str(&line);
    }
    Ok(measured)
}

fn measure_in_a_process(taker: &str, recording: &Recording, count: usize) -> Result<u64, Failure> {
    let program = env::current_exe().map_err(Failure::ProgramNotRun)?;
    let output =
        output_of(Command::new(program).args([taker, &recording.name, &count.to_string()]))?;
    number_in(output.trim(), &output)
}

fn measure_one(taker: &str, name: &str, count: &str) -> Result<Measured, Failure> {
    let taker = match taker {
        ENGINE => Taker::Engine,
        REFERENCE => Taker::Reference,
        _ => return Err(Failure::UnknownArguments(USAGE.to_owned())),
    };
    let count = number_in(count, count)?;
    let output = output_of_the_recording(&folder_of_the_recordings(), name)?;
    let bytes = repeated_to(&output, usize::try_from(count).unwrap_or(usize::MAX));
    Ok(Measured {
        text: format!("{}\n", bytes_of_memory_of(taker, &bytes)?),
        holds: true,
    })
}

fn output_of_the_recording(folder: &Path, name: &str) -> Result<Vec<u8>, Failure> {
    recordings_in(folder)?
        .into_iter()
        .find(|recording| recording.name == name)
        .map(|recording| recording.output)
        .ok_or_else(|| Failure::RecordingMissing(name.to_owned()))
}

fn bytes_until_the_rows_are_saved(output: &[u8]) -> Result<usize, Failure> {
    let mut terminal = Terminal::new(SIZE).map_err(Failure::Engine)?;
    let mut given = 0;
    let mut most_rows = 0;
    let mut repetitions_without_growth = 0;
    while repetitions_without_growth < SIZE.rows {
        let rows_before = most_rows;
        for part in output.chunks(BYTES_BETWEEN_TWO_LOOKS) {
            terminal.take(part);
            given += part.len();
            most_rows = most_rows.max(terminal.count_of_rows_of_the_history());
            if most_rows >= ROWS_THAT_ARE_SAVED {
                return Ok(given);
            }
        }
        if most_rows == rows_before {
            repetitions_without_growth += 1;
        } else {
            repetitions_without_growth = 0;
        }
    }
    Err(Failure::HistoryStoppedGrowing { rows: most_rows })
}

fn bytes_of_memory_of(taker: Taker, output: &[u8]) -> Result<u64, Failure> {
    let mut screens = (0..TERMINALS)
        .map(|_| Screen::new(taker, SIZE))
        .collect::<Result<Vec<_>, _>>()?;
    let when_new = footprint_of_this_process()?;
    for screen in &mut screens {
        screen.take_in_blocks(output);
        screen.compress_all()?;
    }
    let when_filled = footprint_of_this_process()?;
    drop(screens);
    Ok(when_filled.saturating_sub(when_new))
}

fn footprint_of_this_process() -> Result<u64, Failure> {
    let pid = process::id().to_string();
    footprint_in(&output_of(
        Command::new(FOOTPRINT).args(["-p", &pid, "-f", "bytes"]),
    )?)
}

fn output_of(command: &mut Command) -> Result<String, Failure> {
    let output = command.output().map_err(Failure::ProgramNotRun)?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(Failure::ProgramFailed(
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ))
    }
}

fn footprint_in(text: &str) -> Result<u64, Failure> {
    let number = text
        .split_once(WORD_BEFORE_THE_FOOTPRINT)
        .and_then(|(_, after)| after.split_whitespace().next())
        .unwrap_or_default();
    number_in(number, text)
}

fn number_in(number: &str, text: &str) -> Result<u64, Failure> {
    number.parse().map_err(|cause| Failure::NumberNotFound {
        text: text.to_owned(),
        cause,
    })
}

#[cfg(test)]
mod tests {
    use super::{bytes_until_the_rows_are_saved, footprint_in, measure_the_memory};
    use crate::failure::Failure;

    #[test]
    fn the_footprint_is_read_from_the_line_of_the_process() {
        let text = "====\nmemory [23941]: 64-bit    Footprint: 1032432 B (16384 bytes per page)\n";
        assert_eq!(footprint_in(text).unwrap(), 1_032_432);
        assert!(matches!(
            footprint_in("no such process"),
            Err(Failure::NumberNotFound { .. })
        ));
    }

    #[test]
    fn a_recording_is_repeated_until_10000_rows_are_saved() {
        let count = bytes_until_the_rows_are_saved(b"abc\r\n").unwrap();
        assert_eq!(count, 10_049 * 5);
    }

    #[test]
    fn a_recording_that_saves_no_row_is_refused() {
        assert!(matches!(
            bytes_until_the_rows_are_saved(b"abc\r"),
            Err(Failure::HistoryStoppedGrowing { rows: 0 })
        ));
    }

    #[test]
    fn other_arguments_are_refused() {
        for arguments in [vec!["engine"], vec!["other", "a", "1"]] {
            let arguments = arguments.into_iter().map(str::to_owned).collect::<Vec<_>>();
            assert!(matches!(
                measure_the_memory(&arguments),
                Err(Failure::UnknownArguments(_))
            ));
        }
    }
}
