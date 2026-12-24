use std::io::{ErrorKind, Read, Write};
use std::mem;
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

const MOST_READ_A_ROUND: usize = 64 * 1_024;
const PIECE: usize = 16 * 1_024;
const LONGEST_SILENCE_OF_A_VIEWER: Duration = Duration::from_mins(1);

#[derive(Debug)]
pub struct Line {
    stream: UnixStream,
    came: Vec<u8>,
    leaving: Vec<u8>,
    written: usize,
    takes_nothing_since: Option<Instant>,
    is_over: bool,
}

impl Line {
    pub fn over(stream: UnixStream) -> Self {
        let is_over = stream.set_nonblocking(true).is_err();
        Self {
            stream,
            came: Vec::new(),
            leaving: Vec::new(),
            written: 0,
            takes_nothing_since: None,
            is_over,
        }
    }

    pub fn is_over(&self) -> bool {
        self.is_over
    }

    pub fn has_unsent(&self) -> bool {
        !self.leaving.is_empty()
    }

    pub fn is_given_up_at(&self) -> Option<Instant> {
        self.takes_nothing_since
            .map(|since| since + LONGEST_SILENCE_OF_A_VIEWER)
    }

    pub fn receive(&mut self) {
        let mut piece = [0; PIECE];
        let mut received = 0;
        while received < MOST_READ_A_ROUND {
            let most = PIECE.min(MOST_READ_A_ROUND - received);
            match self.stream.read(piece.get_mut(..most).unwrap_or_default()) {
                Ok(0) => {
                    self.is_over = true;
                    return;
                }
                Ok(count) => {
                    received += count;
                    self.came
                        .extend_from_slice(piece.get(..count).unwrap_or_default());
                }
                Err(cause) if cause.kind() == ErrorKind::Interrupted => {}
                Err(cause) => {
                    self.is_over |= cause.kind() != ErrorKind::WouldBlock;
                    return;
                }
            }
        }
    }

    pub fn hand_out_what_came(&mut self) -> Vec<u8> {
        mem::take(&mut self.came)
    }

    pub fn keep_for_later(&mut self, rest: Vec<u8>) {
        self.came = rest;
    }

    pub fn put(&mut self, message: Vec<u8>) {
        if self.leaving.is_empty() {
            self.leaving = message;
        } else {
            self.leaving.extend(message);
        }
    }

    pub fn send(&mut self, now: Instant) -> bool {
        while self.written < self.leaving.len() {
            let rest = self.leaving.get(self.written..).unwrap_or_default();
            match self.stream.write(rest) {
                Ok(count) => {
                    self.written += count;
                    self.takes_nothing_since = None;
                }
                Err(cause) if cause.kind() == ErrorKind::Interrupted => {}
                Err(cause) => {
                    self.is_over |= cause.kind() != ErrorKind::WouldBlock;
                    self.takes_nothing_since.get_or_insert(now);
                    return false;
                }
            }
        }
        self.leaving = Vec::new();
        self.written = 0;
        true
    }
}

impl AsFd for Line {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.stream.as_fd()
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::os::unix::net::UnixStream;

    use nix::sys::socket::{setsockopt, sockopt};

    use super::Line;

    const A_MEBIBYTE: usize = 1_024 * 1_024;
    const ROOM_FOR_ALL_THAT_WAITS: usize = 2 * A_MEBIBYTE;

    #[test]
    fn a_viewer_that_sent_1_mib_is_read_in_rounds_of_64_kib() {
        let (stream, mut viewer) = UnixStream::pair().unwrap();
        for end in [&stream, &viewer] {
            setsockopt(end, sockopt::SndBuf, &ROOM_FOR_ALL_THAT_WAITS).unwrap();
            setsockopt(end, sockopt::RcvBuf, &ROOM_FOR_ALL_THAT_WAITS).unwrap();
        }
        viewer.set_nonblocking(true).unwrap();
        viewer.write_all(&vec![1; A_MEBIBYTE]).unwrap();
        let mut line = Line::over(stream);
        for _ in 0..16 {
            line.receive();
            assert_eq!(line.hand_out_what_came().len(), 64 * 1_024);
        }
        line.receive();
        assert_eq!(line.hand_out_what_came(), [0_u8; 0]);
    }
}
