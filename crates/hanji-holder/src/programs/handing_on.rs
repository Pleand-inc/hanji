use std::io::{self, ErrorKind};
use std::os::fd::{BorrowedFd, OwnedFd};

use hanji_system::{End, OpenFiles, Program, PseudoTerminal};
use serde::{Deserialize, Serialize};

use super::run::{Run, Stage};
use super::table::{Programs, RunNumber, Settings};
use super::waiting_input::WaitingInput;
use super::wanted::TerminalNumber;
use crate::moments::{Moment, Moments};

#[derive(Debug, Serialize, Deserialize)]
struct WrittenEnd {
    end: End,
    until: Moment,
}

#[derive(Debug, Serialize, Deserialize)]
struct WrittenRun {
    number: u64,
    terminal: Option<u64>,
    process: i32,
    ended: Option<WrittenEnd>,
    waiting_input: Vec<u8>,
    is_a_command: bool,
    output_is_over: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WrittenPrograms {
    open_files: OpenFiles,
    runs: Vec<WrittenRun>,
    runs_begun: u64,
}

impl WrittenRun {
    fn of((number, run): (&RunNumber, &Run), moments: Moments) -> Self {
        Self {
            number: number.0,
            terminal: run.terminal.map(|terminal| terminal.0),
            process: run.program.number(),
            ended: match run.stage {
                Stage::Ended { end, until } => Some(WrittenEnd {
                    end,
                    until: moments.written(until),
                }),
                Stage::Starting { .. } | Stage::Running | Stage::Leaving { .. } => None,
            },
            waiting_input: run.input.bytes(),
            is_a_command: run.is_a_command,
            output_is_over: run.output_is_over,
        }
    }

    fn read(self, pair: PseudoTerminal, moments: Moments) -> io::Result<(RunNumber, Run)> {
        let run = Run {
            terminal: self.terminal.map(TerminalNumber),
            stage: self.ended.map_or(Stage::Running, |ended| Stage::Ended {
                end: ended.end,
                until: moments.read(ended.until),
            }),
            program: Program::numbered(self.process).ok_or(ErrorKind::InvalidData)?,
            distribution: None,
            pair,
            input: WaitingInput::that_holds(self.waiting_input),
            is_a_command: self.is_a_command,
            output_is_over: self.output_is_over,
        };
        Ok((RunNumber(self.number), run))
    }
}

impl WrittenPrograms {
    #[must_use]
    pub fn open_files(&self) -> OpenFiles {
        self.open_files
    }
}

impl Programs {
    #[must_use]
    pub fn written(&self, moments: Moments) -> WrittenPrograms {
        WrittenPrograms {
            open_files: self.settings.open_files,
            runs: self
                .runs
                .iter()
                .map(|run| WrittenRun::of(run, moments))
                .collect(),
            runs_begun: self.runs_begun,
        }
    }

    #[must_use]
    pub fn descriptors(&self) -> Vec<BorrowedFd<'_>> {
        self.runs
            .values()
            .flat_map(|run| run.pair.both_ends())
            .collect()
    }

    pub fn handed_on(
        settings: Settings,
        (written, descriptors): (WrittenPrograms, Vec<OwnedFd>),
        moments: Moments,
    ) -> io::Result<Self> {
        let mut programs = Self::new(settings);
        programs.runs_begun = written.runs_begun;
        let mut descriptors = descriptors.into_iter();
        for run in written.runs {
            let (Some(primary), Some(replica)) = (descriptors.next(), descriptors.next()) else {
                return Err(ErrorKind::UnexpectedEof.into());
            };
            let pair = PseudoTerminal::of_both_ends(primary, replica);
            let (number, run) = run.read(pair, moments)?;
            programs.runs.insert(number, run);
        }
        Ok(programs)
    }
}
