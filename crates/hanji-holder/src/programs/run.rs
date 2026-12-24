use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, WaitOptions, WaitStatus, waitpid};
use serde::{Deserialize, Serialize};

use super::pair::Pair;
use super::signals::{reaches_the_group, reaches_the_program};
use super::waiting_input::WaitingInput;
use super::wanted::TerminalNumber;

const FROM_THE_HANG_UP_TO_THE_KILL: Duration = Duration::from_secs(5);
const STOPS_OF_A_PROGRAM_IN_THE_BACKGROUND: [i32; 2] =
    [Signal::TTIN.as_raw(), Signal::TTOU.as_raw()];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum End {
    Status(i32),
    Signal(i32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Change {
    Stopped(i32),
    Ended(End),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Stage {
    Starting {
        secret: String,
        until: Instant,
    },
    Running,
    Ended {
        end: End,
        until: Instant,
    },
    Leaving {
        until: Option<Instant>,
        foreground: Option<Pid>,
    },
}

impl Stage {
    pub fn until(&self) -> Option<Instant> {
        match self {
            Self::Starting { until, .. } | Self::Ended { until, .. } => Some(*until),
            Self::Running => None,
            Self::Leaving { until, .. } => *until,
        }
    }
}

#[derive(Debug)]
pub struct Run {
    pub terminal: Option<TerminalNumber>,
    pub stage: Stage,
    pub process: Pid,
    pub pair: Pair,
    pub input: WaitingInput,
    pub is_a_command: bool,
    pub output_is_over: bool,
}

fn change_told_by(status: WaitStatus) -> Option<Change> {
    status
        .stopping_signal()
        .map(Change::Stopped)
        .or_else(|| status.exit_status().map(End::Status).map(Change::Ended))
        .or_else(|| {
            status
                .terminating_signal()
                .map(End::Signal)
                .map(Change::Ended)
        })
}

impl Run {
    pub fn change(&self) -> Option<Change> {
        waitpid(
            Some(self.process),
            WaitOptions::NOHANG | WaitOptions::UNTRACED,
        )
        .ok()
        .flatten()
        .and_then(|(_, status)| change_told_by(status))
    }

    pub fn read(&mut self) -> Vec<u8> {
        let read = self.pair.read();
        self.output_is_over = read.is_the_last;
        read.bytes
    }

    pub fn write(&mut self) {
        if self.input.write_to(self.pair.primary()).is_err() {
            self.input.drop_all();
        }
    }

    pub fn goes_on_after(&self, stop: i32) {
        if self.is_a_command
            && self.stage == Stage::Running
            && !STOPS_OF_A_PROGRAM_IN_THE_BACKGROUND.contains(&stop)
        {
            reaches_the_program(self.process, Signal::CONT);
        }
    }

    fn other_group_in_the_foreground(&self) -> Option<Pid> {
        self.pair
            .group_in_the_foreground()
            .filter(|group| *group != self.process)
    }

    fn leave(&mut self, until: Option<Instant>, signals: &[Signal]) {
        let foreground = self.other_group_in_the_foreground();
        for signal in signals {
            reaches_the_program(self.process, *signal);
            if let Some(group) = foreground {
                reaches_the_group(group, *signal);
            }
        }
        self.input.drop_all();
        self.stage = Stage::Leaving { until, foreground };
    }

    pub fn hang_up(&mut self, now: Instant) {
        self.leave(
            Some(now + FROM_THE_HANG_UP_TO_THE_KILL),
            &[Signal::HUP, Signal::CONT],
        );
    }

    pub fn kill(&mut self) {
        self.leave(None, &[Signal::KILL]);
    }

    pub fn kill_what_ignored_the_hang_up(&mut self) {
        if let Stage::Leaving { until, foreground } = &mut self.stage {
            *until = None;
            reaches_the_program(self.process, Signal::KILL);
            if let Some(group) = foreground {
                reaches_the_group(*group, Signal::KILL);
            }
        }
    }

    pub fn works_in_the_foreground(&self) -> bool {
        self.other_group_in_the_foreground().is_some()
    }
}
