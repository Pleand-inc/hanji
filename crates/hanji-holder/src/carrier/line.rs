use std::io::{self, ErrorKind, Read, Write};
use std::net::TcpStream;
use std::os::fd::{AsFd, BorrowedFd};
use std::time::Instant;

use rustls::ClientConnection;

use super::cut::Cut;
use crate::closed_ends::unless_the_other_end_has_closed;

#[derive(Debug)]
pub(super) struct Line {
    stream: TcpStream,
    tls: ClientConnection,
    last: Option<Instant>,
}

fn unless_it_waits(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(cause) if cause.kind() == ErrorKind::WouldBlock => Ok(()),
        Ok(()) => Ok(()),
        Err(cause) => Err(cause),
    }
}

impl Line {
    pub(super) const fn over(stream: TcpStream, tls: ClientConnection, last: Instant) -> Self {
        Self {
            stream,
            tls,
            last: Some(last),
        }
    }

    fn limit_the_next_wait(&self) -> io::Result<()> {
        let Some(last) = self.last else {
            return Ok(());
        };
        let left = last.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(ErrorKind::TimedOut.into());
        }
        unless_the_other_end_has_closed(self.stream.set_read_timeout(Some(left)))?;
        unless_the_other_end_has_closed(self.stream.set_write_timeout(Some(left)))
    }

    fn receive(&mut self) -> io::Result<usize> {
        loop {
            self.limit_the_next_wait()?;
            match self.tls.read_tls(&mut self.stream) {
                Err(cause) if cause.kind() == ErrorKind::Interrupted => {}
                received => return received,
            }
        }
    }

    fn send_what_is_sealed(&mut self) -> io::Result<()> {
        while self.tls.wants_write() {
            self.limit_the_next_wait()?;
            match self.tls.write_tls(&mut self.stream) {
                Ok(0) => return Err(ErrorKind::WriteZero.into()),
                Ok(_) => {}
                Err(cause) if cause.kind() == ErrorKind::Interrupted => {}
                Err(cause) => return Err(cause),
            }
        }
        Ok(())
    }

    pub(super) fn shake_hands(&mut self) -> Result<(), Cut> {
        while self.tls.is_handshaking() {
            self.send_what_is_sealed().map_err(Cut::of_the_line)?;
            if self.receive().map_err(Cut::of_the_line)? == 0 {
                return Err(Cut::of_the_line(ErrorKind::UnexpectedEof.into()));
            }
            let read = self.tls.process_new_packets();
            let sent = self.send_what_is_sealed();
            read.map_err(Cut::NotVerified)?;
            sent.map_err(Cut::of_the_line)?;
        }
        Ok(())
    }

    pub(super) fn waits_no_more(&mut self) -> io::Result<()> {
        self.last = None;
        self.stream.set_nonblocking(true)
    }

    fn receive_more(&mut self) -> io::Result<()> {
        self.receive()?;
        let read = self.tls.process_new_packets();
        let sent = unless_it_waits(self.send_what_is_sealed());
        read.map_err(io::Error::other)?;
        sent
    }
}

impl Read for Line {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        loop {
            match self.tls.reader().read(bytes) {
                Err(cause) if cause.kind() == ErrorKind::WouldBlock => self.receive_more()?,
                read => return read,
            }
        }
    }
}

impl Write for Line {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        unless_it_waits(self.send_what_is_sealed())?;
        let taken = self.tls.writer().write(bytes)?;
        unless_it_waits(self.send_what_is_sealed())?;
        if taken == 0 && !bytes.is_empty() {
            Err(ErrorKind::WouldBlock.into())
        } else {
            Ok(taken)
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        self.send_what_is_sealed()
    }
}

impl AsFd for Line {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.stream.as_fd()
    }
}
