use rustix::io::Errno;
use rustix::process::{
    Pid, Signal, WaitOptions, WaitStatus, kill_process, kill_process_group, test_kill_process,
    test_kill_process_group, waitpid,
};

use crate::{Change, End, Stop, WayToEnd};

const STOPS_IN_THE_BACKGROUND: [i32; 2] = [Signal::TTIN.as_raw(), Signal::TTOU.as_raw()];

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Program {
    pub(super) process: Pid,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Group {
    pub(super) leader: Pid,
}

const fn signals_of(way: WayToEnd) -> &'static [Signal] {
    match way {
        WayToEnd::HangUp => &[Signal::HUP, Signal::CONT],
        WayToEnd::Kill => &[Signal::KILL],
    }
}

fn stop_by(signal: i32) -> Stop {
    if STOPS_IN_THE_BACKGROUND.contains(&signal) {
        Stop::InTheBackground
    } else {
        Stop::InTheForeground
    }
}

fn change_told_by(status: WaitStatus) -> Option<Change> {
    status
        .stopping_signal()
        .map(stop_by)
        .map(Change::Stopped)
        .or_else(|| status.exit_status().map(End::Status).map(Change::Ended))
        .or_else(|| {
            status
                .terminating_signal()
                .map(End::Signal)
                .map(Change::Ended)
        })
}

impl Group {
    fn gets(&self, signal: Signal) -> bool {
        kill_process_group(self.leader, signal).is_ok()
    }

    pub fn kill(&self) {
        self.gets(Signal::KILL);
    }

    #[must_use]
    pub fn is_there(&self) -> bool {
        test_kill_process_group(self.leader).is_ok()
    }

    #[must_use]
    pub fn has_ended(&self) -> bool {
        test_kill_process_group(self.leader) == Err(Errno::SRCH)
    }
}

impl Program {
    #[must_use]
    pub fn numbered(number: i32) -> Option<Self> {
        Pid::from_raw(number).map(|process| Self { process })
    }

    #[must_use]
    pub fn number(&self) -> i32 {
        self.process.as_raw_pid()
    }

    #[must_use]
    pub fn group(&self) -> Group {
        Group {
            leader: self.process,
        }
    }

    #[must_use]
    pub fn change(&self) -> Option<Change> {
        waitpid(
            Some(self.process),
            WaitOptions::NOHANG | WaitOptions::UNTRACED,
        )
        .ok()
        .flatten()
        .and_then(|(_, status)| change_told_by(status))
    }

    fn gets(&self, signal: Signal) -> bool {
        self.group().gets(signal) || kill_process(self.process, signal).is_ok()
    }

    pub fn go_on(&self) {
        self.gets(Signal::CONT);
    }

    pub fn kill(&self) {
        self.gets(Signal::KILL);
    }

    pub fn end_with(&self, foreground: Option<&Group>, way: WayToEnd) {
        for signal in signals_of(way) {
            self.gets(*signal);
            if let Some(group) = foreground {
                group.gets(*signal);
            }
        }
    }

    #[must_use]
    pub fn is_there(&self) -> bool {
        test_kill_process(self.process).is_ok()
    }
}
