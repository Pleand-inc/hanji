use std::ffi::OsString;
use std::fs;
use std::io;
use std::os::fd::RawFd;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;

use nix::errno::Errno;
use nix::unistd::close;
use rustix::process::{ioctl_tiocsctty, setsid};
use signal_hook::consts::FORBIDDEN;
use signal_hook::iterator::Signals;
use signal_hook::low_level::emulate_default_handler;

use crate::Failure;

const EVERY_SIGNAL: std::ops::RangeInclusive<i32> = 1..=31;
const FOLDER_OF_THE_OPEN_DESCRIPTORS: &str = "/dev/fd";
const LAST_DESCRIPTOR_OF_THE_TERMINAL: RawFd = 2;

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

fn open_descriptors() -> io::Result<Vec<RawFd>> {
    let mut descriptors = Vec::new();
    for entry in fs::read_dir(FOLDER_OF_THE_OPEN_DESCRIPTORS)? {
        let name = entry?.file_name();
        let number = name.to_string_lossy().parse().map_err(io::Error::other)?;
        descriptors.push(number);
    }
    Ok(descriptors)
}

fn close_one_that_is_still_open(descriptor: RawFd) -> io::Result<()> {
    match close(descriptor) {
        Ok(()) | Err(Errno::EBADF) => Ok(()),
        Err(cause) => Err(cause.into()),
    }
}

fn keep_the_terminal_alone() -> io::Result<()> {
    open_descriptors()?
        .into_iter()
        .filter(|descriptor| *descriptor > LAST_DESCRIPTOR_OF_THE_TERMINAL)
        .try_for_each(close_one_that_is_still_open)
}

#[must_use]
pub fn become_the_program(mut program: Command) -> Failure {
    match keep_the_terminal_alone() {
        Ok(()) => program.exec().into(),
        Err(cause) => cause.into(),
    }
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
