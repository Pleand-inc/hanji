use std::env;
use std::io;
use std::os::unix::process::CommandExt;
use std::process::{self, Child, ExitStatus};
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, ioctl_tiocsctty, kill_process_group, setsid};

use super::failure::Failure;
use super::order::{BECOME_THE_PROGRAM, Command};
use super::pair::Pair;

const SIGNALS_AFTER_THE_LAST_KEY: [(Duration, Signal); 2] = [
    (Duration::from_secs(2), Signal::HUP),
    (Duration::from_secs(4), Signal::KILL),
];

pub struct Program {
    child: Child,
    end: Option<ExitStatus>,
    last_key: Option<Instant>,
    signals_sent: usize,
}

impl Program {
    pub fn start(command: &Command, pair: &Pair) -> Result<Self, Failure> {
        let child = process::Command::new(env::current_exe().map_err(Failure::ProgramNotRun)?)
            .arg(BECOME_THE_PROGRAM)
            .arg(&command.program)
            .args(&command.arguments)
            .stdin(pair.replica_for_a_program().map_err(Failure::NoPair)?)
            .stdout(pair.replica_for_a_program().map_err(Failure::NoPair)?)
            .stderr(pair.replica_for_a_program().map_err(Failure::NoPair)?)
            .spawn()
            .map_err(Failure::ProgramNotRun)?;
        Ok(Self {
            child,
            end: None,
            last_key: None,
            signals_sent: 0,
        })
    }

    pub fn has_ended(&mut self) -> Result<bool, Failure> {
        self.end = self.child.try_wait().map_err(Failure::ProgramNotWatched)?;
        Ok(self.end.is_some())
    }

    pub fn told_its_end(&self) -> Result<(), Failure> {
        match self.end {
            _ if self.signals_sent > 0 => Err(Failure::ProgramDidNotEnd),
            Some(status) if !status.success() => Err(Failure::ProgramFailed(status)),
            Some(_) | None => Ok(()),
        }
    }

    pub fn has_to_end_soon(&mut self) -> Result<(), Failure> {
        let last_key = *self.last_key.get_or_insert_with(Instant::now);
        let next = SIGNALS_AFTER_THE_LAST_KEY.get(self.signals_sent);
        if let Some((after, signal)) = next
            && last_key.elapsed() >= *after
            && self.end.is_none()
        {
            self.signals_sent += 1;
            kill_process_group(Pid::from_child(&self.child), *signal)
                .map_err(|cause| Failure::ProgramNotStopped(cause.into()))?;
        }
        Ok(())
    }
}

#[must_use]
pub fn become_the_program(command: &Command) -> Failure {
    match take_the_terminal() {
        Ok(()) => Failure::ProgramNotRun(
            process::Command::new(&command.program)
                .args(&command.arguments)
                .exec(),
        ),
        Err(cause) => Failure::NoTerminal(cause),
    }
}

fn take_the_terminal() -> io::Result<()> {
    setsid()?;
    ioctl_tiocsctty(io::stdin()).map_err(io::Error::from)
}
