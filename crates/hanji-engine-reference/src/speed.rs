use std::time::Duration;

use hanji_engine::terminal::Size;
use rustix::time::{ClockId, clock_gettime};

use crate::failure::Failure;
use crate::measuring::{Measured, Screen, Taker, repeated_to};
use crate::recordings::{self, Program, Recording, folder_of_the_recordings, recordings_in};

const BYTES_OF_A_PASS: usize = 32 * 1_024 * 1_024;
const PASSES_OF_A_ROUND: usize = 7;
const ROUNDS: usize = 3;
const LETTERS_OF_A_LINE: usize = 78;
const SIZE_FOR_THE_LINES: Size = Size {
    columns: 80,
    rows: 24,
};

const TIMES_FOR_A_RECORDING: u32 = 1;
const TIMES_FOR_THE_LINES: u32 = 2;

const MEASURED_RECORDINGS: [(Program, recordings::Screen); 3] = [
    (Program::ClaudeCode, recordings::Screen::Main),
    (Program::ClaudeCode, recordings::Screen::Alternate),
    (Program::Vim, recordings::Screen::Alternate),
];

#[derive(Clone, PartialEq, Eq, Debug)]
struct Input {
    name: String,
    size: Size,
    bytes: Vec<u8>,
    times: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Round {
    engine: Duration,
    reference: Duration,
}

impl Round {
    fn holds(self, times: u32) -> bool {
        self.engine <= self.reference.saturating_mul(times)
    }
}

pub fn measure_the_speed() -> Result<Measured, Failure> {
    let recordings = recordings_in(&folder_of_the_recordings())?;
    let mut measured = nothing_measured();
    for (program, screen) in MEASURED_RECORDINGS {
        let mut inputs = inputs_of(&recordings, program, screen).peekable();
        if inputs.peek().is_none() {
            let missing = Failure::RecordingMissing(format!("{program:?} on {screen:?}"));
            add_to(&mut measured, &format!("{missing}\n"), false);
        }
        for input in inputs {
            measure_into(&mut measured, &input)?;
        }
    }
    measure_into(&mut measured, &input_of_letters())?;
    Ok(measured)
}

pub fn measure_the_speed_of_plain_text() -> Result<Measured, Failure> {
    let mut measured = nothing_measured();
    measure_into(&mut measured, &input_of_letters())?;
    Ok(measured)
}

fn nothing_measured() -> Measured {
    Measured {
        text: String::new(),
        holds: true,
    }
}

fn inputs_of(
    recordings: &[Recording],
    program: Program,
    screen: recordings::Screen,
) -> impl Iterator<Item = Input> {
    recordings
        .iter()
        .filter(move |recording| {
            recording.told.program == program && recording.told.screen == screen
        })
        .map(|recording| Input {
            name: recording.name.clone(),
            size: recording.told.size(),
            bytes: repeated_to(&recording.output, BYTES_OF_A_PASS),
            times: TIMES_FOR_A_RECORDING,
        })
}

fn input_of_letters() -> Input {
    Input {
        name: "lines of ASCII letters".to_owned(),
        size: SIZE_FOR_THE_LINES,
        bytes: lines_of_letters(BYTES_OF_A_PASS),
        times: TIMES_FOR_THE_LINES,
    }
}

fn lines_of_letters(count: usize) -> Vec<u8> {
    let line = (b'a'..=b'z')
        .chain(b'A'..=b'Z')
        .cycle()
        .take(LETTERS_OF_A_LINE)
        .chain(*b"\r\n")
        .collect::<Vec<_>>();
    repeated_to(&line, count)
}

fn measure_into(measured: &mut Measured, input: &Input) -> Result<(), Failure> {
    for number in 1..=ROUNDS {
        let round = Round {
            engine: best_pass_of(Taker::Engine, input)?,
            reference: best_pass_of(Taker::Reference, input)?,
        };
        let holds = round.holds(input.times);
        let line = format!(
            "{}, round {number}: the engine {:?}, the reference {:?}, at most {} times allowed: {}\n",
            input.name,
            round.engine,
            round.reference,
            input.times,
            if holds { "holds" } else { "does not hold" }
        );
        add_to(measured, &line, holds);
    }
    Ok(())
}

fn add_to(measured: &mut Measured, line: &str, holds: bool) {
    measured.text.push_str(line);
    measured.holds &= holds;
}

fn best_pass_of(taker: Taker, input: &Input) -> Result<Duration, Failure> {
    let mut best = Duration::MAX;
    for _ in 0..PASSES_OF_A_ROUND {
        let mut screen = Screen::new(taker, input.size)?;
        let start = processor_time();
        screen.take_in_blocks(&input.bytes);
        best = best.min(processor_time().saturating_sub(start));
    }
    Ok(best)
}

fn processor_time() -> Duration {
    let time = clock_gettime(ClockId::ProcessCPUTime);
    let seconds = Duration::from_secs(u64::try_from(time.tv_sec).unwrap_or(0));
    seconds.saturating_add(Duration::from_nanos(
        u64::try_from(time.tv_nsec).unwrap_or(0),
    ))
}

#[cfg(test)]
mod tests {
    use super::{Round, lines_of_letters};
    use std::time::Duration;

    #[test]
    fn the_plain_text_is_lines_of_letters_that_fit_into_80_columns() {
        let text = lines_of_letters(160);
        assert_eq!(text.len(), 160);
        let lines = text.strip_suffix(b"\r\n").unwrap();
        assert_eq!(lines[78..80], *b"\r\n");
        assert!(lines[80..].iter().all(u8::is_ascii_alphabetic));
    }

    #[test]
    fn a_round_holds_up_to_the_times_that_are_allowed() {
        let round = Round {
            engine: Duration::from_millis(20),
            reference: Duration::from_millis(10),
        };
        assert!(round.holds(2));
        assert!(!round.holds(1));
    }
}
