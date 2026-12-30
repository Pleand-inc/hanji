use std::io;
use std::os::fd::OwnedFd;
use std::process::{Command, Stdio};

use nix::pty::openpty;
use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
use rustix::io::{Errno, FdFlags, fcntl_setfd, read, write};
use rustix::process::Pid;
use rustix::termios::{
    InputModes, OptionalActions, Winsize, tcgetattr, tcgetpgrp, tcsetattr, tcsetwinsize,
};

use super::process::{Group, Program};
use super::waiting::Source;
use crate::{Awaited, Failure, Invocation, Output, Size, Started, Waker};

const MOST_READ_A_ROUND: usize = 64 * 1_024;
const PIECE: usize = 4 * 1_024;

#[derive(Debug)]
pub struct PseudoTerminal {
    pub(super) primary: OwnedFd,
    pub(super) replica: OwnedFd,
}

fn window_of(size: Size) -> Winsize {
    Winsize {
        ws_row: size.rows,
        ws_col: size.columns,
        ws_xpixel: size.columns.saturating_mul(size.cell_width),
        ws_ypixel: size.rows.saturating_mul(size.cell_height),
    }
}

impl PseudoTerminal {
    pub fn open(size: Size) -> Result<Self, Failure> {
        let opened = openpty(None, None).map_err(io::Error::from)?;
        let mut terminal = Self {
            primary: opened.master,
            replica: opened.slave,
        };
        terminal.prepare().map_err(io::Error::from)?;
        terminal.resize(size)?;
        Ok(terminal)
    }

    fn prepare(&self) -> Result<(), Errno> {
        fcntl_setfd(&self.primary, FdFlags::CLOEXEC)?;
        fcntl_setfd(&self.replica, FdFlags::CLOEXEC)?;
        self.edit_lines_in_whole_characters()?;
        fcntl_setfl(
            &self.primary,
            fcntl_getfl(&self.primary)? | OFlags::NONBLOCK,
        )
    }

    fn edit_lines_in_whole_characters(&self) -> Result<(), Errno> {
        let mut modes = tcgetattr(&self.replica)?;
        modes.input_modes |= InputModes::IUTF8;
        tcsetattr(&self.replica, OptionalActions::Now, &modes)
    }

    pub fn resize(&mut self, size: Size) -> Result<(), Failure> {
        tcsetwinsize(&self.primary, window_of(size)).map_err(|cause| io::Error::from(cause).into())
    }

    fn replica_for_a_program(&self) -> io::Result<Stdio> {
        self.replica.try_clone().map(Stdio::from)
    }

    pub fn start(&mut self, start: &Invocation, _at_its_end: &Waker) -> Result<Started, Failure> {
        let mut command = Command::new(&start.program);
        if let Some(folder) = &start.folder {
            command.current_dir(folder);
        }
        let child = command
            .args(&start.arguments)
            .env_clear()
            .envs(&start.environment)
            .stdin(self.replica_for_a_program()?)
            .stdout(self.replica_for_a_program()?)
            .stderr(self.replica_for_a_program()?)
            .spawn()?;
        Ok(Started {
            program: Program {
                process: Pid::from_child(&child),
            },
            distribution: None,
        })
    }

    #[must_use]
    pub fn group_in_the_foreground(&self) -> Option<Group> {
        tcgetpgrp(&self.primary).ok().map(|leader| Group { leader })
    }

    pub fn read(&mut self) -> Output {
        let mut piece = [0; PIECE];
        let mut bytes = Vec::new();
        let is_the_last = loop {
            let most = PIECE.min(MOST_READ_A_ROUND.saturating_sub(bytes.len()));
            if most == 0 {
                break false;
            }
            match read(&self.primary, piece.get_mut(..most).unwrap_or_default()) {
                Err(Errno::INTR) => {}
                Err(Errno::AGAIN) => break false,
                Ok(0) | Err(_) => break true,
                Ok(count) => bytes.extend_from_slice(piece.get(..count).unwrap_or_default()),
            }
        };
        Output { bytes, is_the_last }
    }

    pub fn write(&mut self, bytes: &[u8]) -> Result<usize, Failure> {
        loop {
            match write(&self.primary, bytes) {
                Ok(count) => return Ok(count),
                Err(Errno::INTR) => {}
                Err(Errno::AGAIN) => return Ok(0),
                Err(cause) => return Err(io::Error::from(cause).into()),
            }
        }
    }
}

impl Awaited for PseudoTerminal {
    fn source(&self) -> Source {
        Source::of(&self.primary)
    }
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::os::unix::net::UnixDatagram;

    use nix::sys::socket::{setsockopt, sockopt};

    use super::PseudoTerminal;

    const ROOM_FOR_ALL_THAT_WAITS: usize = 1_024 * 1_024;
    const PIECES: usize = 100;
    const BYTES_OF_A_PIECE: usize = 1_000;

    #[test]
    fn a_program_that_prints_in_uneven_pieces_is_read_up_to_64_kib_a_round() {
        let (primary, printing) = UnixDatagram::pair().unwrap();
        for end in [&primary, &printing] {
            setsockopt(end, sockopt::SndBuf, &ROOM_FOR_ALL_THAT_WAITS).unwrap();
            setsockopt(end, sockopt::RcvBuf, &ROOM_FOR_ALL_THAT_WAITS).unwrap();
            end.set_nonblocking(true).unwrap();
        }
        for _ in 0..PIECES {
            printing.send(&[b'x'; BYTES_OF_A_PIECE]).unwrap();
        }
        let replica = File::open("/dev/null").unwrap();
        let mut terminal = PseudoTerminal::of_both_ends(primary.into(), replica.into());
        let read = terminal.read();
        assert_eq!(read.bytes.len(), 64 * 1_024);
        assert!(!read.is_the_last);
        assert_eq!(terminal.read().bytes.len(), 34 * BYTES_OF_A_PIECE);
    }
}
