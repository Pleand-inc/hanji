use std::ffi::OsString;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;

use rustix::process::{ioctl_tiocsctty, setsid};
use signal_hook::consts::FORBIDDEN;
use signal_hook::iterator::Signals;
use signal_hook::low_level::emulate_default_handler;

use crate::Failure;

const EVERY_SIGNAL: std::ops::RangeInclusive<i32> = 1..=31;

pub fn take_the_terminal_at_the_standard_input() -> Result<(), Failure> {
    setsid().map_err(io::Error::from)?;
    ioctl_tiocsctty(io::stdin()).map_err(|cause| io::Error::from(cause).into())
}

#[must_use]
pub fn login_shell(shell: &Path) -> Command {
    let mut name = OsString::from("-");
    name.push(shell.file_name().unwrap_or_default());
    let mut command = Command::new(shell);
    command.arg0(name);
    command
}

#[must_use]
pub fn become_the_program(mut program: Command) -> Failure {
    program.exec().into()
}

#[derive(Debug)]
pub struct CaughtSignals(Signals);

impl CaughtSignals {
    pub fn begin() -> Result<Self, Failure> {
        Signals::new(EVERY_SIGNAL.filter(|signal| !FORBIDDEN.contains(signal)))
            .map(Self)
            .map_err(Failure::from)
    }

    pub fn act_on_those_that_came(&mut self) -> Result<(), Failure> {
        self.0
            .pending()
            .try_for_each(emulate_default_handler)
            .map_err(Failure::from)
    }
}
