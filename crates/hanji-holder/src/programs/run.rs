use std::time::{Duration, Instant};

use hanji_system::{End, Group, Program, PseudoTerminal, Started, Stop, WayToEnd};

use super::waiting_input::WaitingInput;
use super::wanted::TerminalNumber;

const LONGEST_START: Duration = Duration::from_secs(10);
const FROM_THE_HANG_UP_TO_THE_KILL: Duration = Duration::from_secs(5);

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Stage {
    Starting {
        secret: Option<String>,
        until: Instant,
    },
    Running,
    Ended {
        end: End,
        until: Instant,
    },
    Leaving {
        until: Option<Instant>,
        foreground: Option<Group>,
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
    pub program: Program,
    pub distribution: Option<String>,
    pub pair: PseudoTerminal,
    pub input: WaitingInput,
    pub is_a_command: bool,
    pub output_is_over: bool,
}

impl Run {
    pub fn that_starts(
        (started, pair): (Started, PseudoTerminal),
        secret: Option<String>,
        now: Instant,
    ) -> Self {
        Self {
            terminal: None,
            stage: Stage::Starting {
                secret,
                until: now + LONGEST_START,
            },
            program: started.program,
            distribution: started.distribution,
            pair,
            input: WaitingInput::default(),
            is_a_command: false,
            output_is_over: false,
        }
    }

    pub fn read(&mut self) -> Vec<u8> {
        let read = self.pair.read();
        self.output_is_over = read.is_the_last;
        read.bytes
    }

    pub fn write(&mut self) {
        if self.input.write_to(&mut self.pair).is_err() {
            self.input.drop_all();
        }
    }

    pub fn goes_on_after(&self, stop: Stop) {
        if self.is_a_command && self.stage == Stage::Running && stop == Stop::InTheForeground {
            self.program.go_on();
        }
    }

    fn other_group_in_the_foreground(&self) -> Option<Group> {
        self.pair
            .group_in_the_foreground()
            .filter(|group| *group != self.program.group())
    }

    fn leave(&mut self, until: Option<Instant>, way: WayToEnd) {
        let foreground = self.other_group_in_the_foreground();
        self.program.end_with(foreground.as_ref(), way);
        self.input.drop_all();
        self.stage = Stage::Leaving { until, foreground };
    }

    pub fn hang_up(&mut self, now: Instant) {
        self.leave(Some(now + FROM_THE_HANG_UP_TO_THE_KILL), WayToEnd::HangUp);
    }

    pub fn kill(&mut self) {
        self.leave(None, WayToEnd::Kill);
    }

    pub fn kill_what_ignored_the_hang_up(&mut self) {
        if let Stage::Leaving { until, foreground } = &mut self.stage {
            *until = None;
            self.program.end_with(foreground.as_ref(), WayToEnd::Kill);
        }
    }

    pub fn works_in_the_foreground(&self) -> bool {
        self.other_group_in_the_foreground().is_some()
    }
}
