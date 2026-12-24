use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::process::Stdio;

use nix::pty::openpty;
use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
use rustix::io::{Errno, FdFlags, fcntl_setfd, read};
use rustix::process::Pid;
use rustix::termios::{
    InputModes, OptionalActions, Winsize, tcgetattr, tcgetpgrp, tcsetattr, tcsetwinsize,
};

use super::wanted::Room;

const MOST_READ_A_ROUND: usize = 64 * 1_024;
const PIECE: usize = 4 * 1_024;

#[derive(Debug)]
pub struct Pair {
    primary: OwnedFd,
    replica: OwnedFd,
}

#[derive(Debug)]
pub struct Read {
    pub bytes: Vec<u8>,
    pub is_the_last: bool,
}

fn size_of(room: Room) -> Winsize {
    Winsize {
        ws_row: room.rows,
        ws_col: room.columns,
        ws_xpixel: room.columns.saturating_mul(room.cell_width),
        ws_ypixel: room.rows.saturating_mul(room.cell_height),
    }
}

impl Pair {
    pub fn open(room: Room) -> io::Result<Self> {
        let opened = openpty(None, None)?;
        let pair = Self {
            primary: opened.master,
            replica: opened.slave,
        };
        fcntl_setfd(&pair.primary, FdFlags::CLOEXEC)?;
        fcntl_setfd(&pair.replica, FdFlags::CLOEXEC)?;
        pair.edit_lines_in_whole_characters()?;
        pair.resize(room)?;
        fcntl_setfl(
            &pair.primary,
            fcntl_getfl(&pair.primary)? | OFlags::NONBLOCK,
        )?;
        Ok(pair)
    }

    pub fn of_both_ends(primary: OwnedFd, replica: OwnedFd) -> Self {
        Self { primary, replica }
    }

    pub fn both_ends(&self) -> [BorrowedFd<'_>; 2] {
        [self.primary.as_fd(), self.replica.as_fd()]
    }

    fn edit_lines_in_whole_characters(&self) -> io::Result<()> {
        let mut modes = tcgetattr(&self.replica)?;
        modes.input_modes |= InputModes::IUTF8;
        tcsetattr(&self.replica, OptionalActions::Now, &modes).map_err(io::Error::from)
    }

    pub fn resize(&self, room: Room) -> io::Result<()> {
        tcsetwinsize(&self.primary, size_of(room)).map_err(io::Error::from)
    }

    pub fn primary(&self) -> BorrowedFd<'_> {
        self.primary.as_fd()
    }

    pub fn replica_for_a_program(&self) -> io::Result<Stdio> {
        self.replica.try_clone().map(Stdio::from)
    }

    pub fn group_in_the_foreground(&self) -> Option<Pid> {
        tcgetpgrp(&self.primary).ok()
    }

    pub fn read(&self) -> Read {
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
        Read { bytes, is_the_last }
    }
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::os::unix::net::UnixDatagram;

    use nix::sys::socket::{setsockopt, sockopt};

    use super::Pair;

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
        let pair = Pair::of_both_ends(primary.into(), replica.into());
        let read = pair.read();
        assert_eq!(read.bytes.len(), 64 * 1_024);
        assert!(!read.is_the_last);
        assert_eq!(pair.read().bytes.len(), 34 * BYTES_OF_A_PIECE);
    }
}
