use std::mem;
use std::time::{Duration, Instant};

use hanji_system::{Awaited, Endpoint, Received, Source};

const MOST_READ_A_ROUND: usize = 64 * 1_024;
const PIECE: usize = 16 * 1_024;
const LONGEST_SILENCE_OF_A_VIEWER: Duration = Duration::from_mins(1);

#[derive(Debug)]
pub struct Line {
    endpoint: Endpoint,
    came: Vec<u8>,
    leaving: Vec<u8>,
    written: usize,
    takes_nothing_since: Option<Instant>,
    is_over: bool,
}

impl Line {
    pub fn over(endpoint: Endpoint) -> Self {
        Self {
            endpoint,
            came: Vec::new(),
            leaving: Vec::new(),
            written: 0,
            takes_nothing_since: None,
            is_over: false,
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
            let room = piece.get_mut(..most).unwrap_or_default();
            match self.endpoint.receive(room) {
                Ok(Received::Bytes(count)) => {
                    received += count;
                    self.came
                        .extend_from_slice(piece.get(..count).unwrap_or_default());
                }
                Ok(Received::NothingYet) => return,
                Ok(Received::TheEnd) | Err(_) => {
                    self.is_over = true;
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
            let sent = self.endpoint.send(rest);
            self.is_over |= sent.is_err();
            let count = sent.unwrap_or_default();
            if count == 0 {
                self.takes_nothing_since.get_or_insert(now);
                return false;
            }
            self.written += count;
            self.takes_nothing_since = None;
        }
        self.leaving = Vec::new();
        self.written = 0;
        true
    }

    pub fn close_once_it_has_sent(self, by: Instant) {
        self.endpoint.close_once_it_has_sent(by);
    }
}

impl Awaited for Line {
    fn source(&self) -> Source {
        self.endpoint.source()
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::io::Write;
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;

    use hanji_system::Endpoint;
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
        let mut line = Line::over(Endpoint::try_from(OwnedFd::from(stream)).unwrap());
        for _ in 0..16 {
            line.receive();
            assert_eq!(line.hand_out_what_came().len(), 64 * 1_024);
        }
        line.receive();
        assert_eq!(line.hand_out_what_came(), [0_u8; 0]);
    }
}
