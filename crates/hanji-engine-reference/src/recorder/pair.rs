use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::process::Stdio;

use hanji_engine::terminal::Size;
use nix::pty::openpty;
use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
use rustix::io::{Errno, FdFlags, fcntl_setfd, read, write};
use rustix::termios::{InputModes, OptionalActions, Winsize, tcgetattr, tcsetattr, tcsetwinsize};

const MOST_READ_AT_ONCE: usize = 64 * 1_024;
const PIECE: usize = 4 * 1_024;
const WIDTH_OF_A_CELL: u16 = 8;
const HEIGHT_OF_A_CELL: u16 = 16;

pub struct Pair {
    primary: OwnedFd,
    replica: OwnedFd,
}

impl Pair {
    pub fn open(size: Size) -> io::Result<Self> {
        let opened = openpty(None, None)?;
        let pair = Self {
            primary: opened.master,
            replica: opened.slave,
        };
        fcntl_setfd(&pair.primary, FdFlags::CLOEXEC)?;
        fcntl_setfd(&pair.replica, FdFlags::CLOEXEC)?;
        let mut modes = tcgetattr(&pair.replica)?;
        modes.input_modes |= InputModes::IUTF8;
        tcsetattr(&pair.replica, OptionalActions::Now, &modes)?;
        tcsetwinsize(
            &pair.primary,
            Winsize {
                ws_row: size.rows,
                ws_col: size.columns,
                ws_xpixel: size.columns.saturating_mul(WIDTH_OF_A_CELL),
                ws_ypixel: size.rows.saturating_mul(HEIGHT_OF_A_CELL),
            },
        )?;
        let flags = fcntl_getfl(&pair.primary)?;
        fcntl_setfl(&pair.primary, flags | OFlags::NONBLOCK)?;
        Ok(pair)
    }

    pub fn primary(&self) -> BorrowedFd<'_> {
        self.primary.as_fd()
    }

    pub fn replica_for_a_program(&self) -> io::Result<Stdio> {
        self.replica.try_clone().map(Stdio::from)
    }

    pub fn read(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut piece = [0; PIECE];
        while bytes.len() < MOST_READ_AT_ONCE {
            match read(&self.primary, &mut piece) {
                Err(Errno::INTR) => {}
                Ok(0) | Err(_) => break,
                Ok(count) => bytes.extend_from_slice(piece.get(..count).unwrap_or_default()),
            }
        }
        bytes
    }

    pub fn write(&self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.is_empty() {
            return Ok(0);
        }
        match write(&self.primary, bytes) {
            Err(Errno::INTR | Errno::AGAIN | Errno::IO) => Ok(0),
            written => written.map_err(io::Error::from),
        }
    }
}
