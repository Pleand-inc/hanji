use std::io::ErrorKind;
use std::os::fd::{AsFd, BorrowedFd};

use tungstenite::{Bytes, Error, Message};

use super::attempt::Socket;
use super::cut::Cut;

pub const MILLISECONDS_UNTIL_A_PING: u64 = 15_000;
pub const MILLISECONDS_OF_SILENCE: u64 = 45_000;

const MOST_MESSAGES_A_TURN: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotSent {
    NotConnected,
    NoRoom,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum Heard {
    Frame(Vec<u8>),
    Words(String),
}

#[derive(Debug)]
pub(super) struct Connection {
    socket: Socket,
    since: u64,
    heard_at: u64,
    pings_at: u64,
    broken: Option<Error>,
    has_unread: bool,
    has_unsent: bool,
}

fn has_to_wait(cause: &Error) -> bool {
    match cause {
        Error::Io(cause) => cause.kind() == ErrorKind::WouldBlock,
        Error::ConnectionClosed
        | Error::AlreadyClosed
        | Error::Tls(_)
        | Error::Capacity(_)
        | Error::Protocol(_)
        | Error::WriteBufferFull(_)
        | Error::Utf8(_)
        | Error::AttackAttempt
        | Error::Url(_)
        | Error::Http(_)
        | Error::HttpFormat(_) => false,
    }
}

fn heard_in(message: Message) -> Result<Option<Heard>, Cut> {
    match message {
        Message::Binary(frame) => Ok(Some(Heard::Frame(frame.into()))),
        Message::Text(words) => Ok(Some(Heard::Words(words.as_str().to_owned()))),
        Message::Ping(_) | Message::Pong(_) | Message::Frame(_) => Ok(None),
        Message::Close(close) => Err(Cut::told_by(close.as_ref())),
    }
}

impl Connection {
    pub(super) fn over(socket: Socket, now: u64) -> Self {
        Self {
            socket,
            since: now,
            heard_at: now,
            pings_at: now.saturating_add(MILLISECONDS_UNTIL_A_PING),
            broken: None,
            has_unread: true,
            has_unsent: false,
        }
    }

    pub(super) fn held_for(&self, now: u64) -> u64 {
        now.saturating_sub(self.since)
    }

    pub(super) fn has_unsent(&self) -> bool {
        self.has_unsent
    }

    fn goes_silent_at(&self) -> u64 {
        self.heard_at.saturating_add(MILLISECONDS_OF_SILENCE)
    }

    pub(super) fn wakes_at(&self) -> u64 {
        if self.has_unread || self.broken.is_some() {
            0
        } else {
            self.pings_at.min(self.goes_silent_at())
        }
    }

    fn read(&mut self, heard: &mut Vec<Heard>, now: u64) -> Result<(), Cut> {
        self.has_unread = false;
        for _ in 0..MOST_MESSAGES_A_TURN {
            match self.socket.read() {
                Ok(message) => {
                    self.heard_at = now;
                    self.pings_at = now.saturating_add(MILLISECONDS_UNTIL_A_PING);
                    heard.extend(heard_in(message)?);
                }
                Err(cause) if has_to_wait(&cause) => return Ok(()),
                Err(cause) => return Err(Cut::Broken(cause)),
            }
        }
        self.has_unread = true;
        Ok(())
    }

    fn write(&mut self, message: Message) -> Result<bool, Error> {
        match self.socket.write(message) {
            Ok(()) => Ok(true),
            Err(Error::WriteBufferFull(_)) => Ok(false),
            Err(cause) if has_to_wait(&cause) => Ok(true),
            Err(cause) => Err(cause),
        }
    }

    fn flush(&mut self) -> Result<(), Error> {
        self.has_unsent = match self.socket.flush() {
            Ok(()) => false,
            Err(cause) if has_to_wait(&cause) => true,
            Err(cause) => return Err(cause),
        };
        Ok(())
    }

    fn ping_when_it_is_quiet(&mut self, now: u64) -> Result<(), Error> {
        if now >= self.pings_at {
            self.pings_at = now.saturating_add(MILLISECONDS_UNTIL_A_PING);
            self.write(Message::Ping(Bytes::new()))?;
        }
        Ok(())
    }

    fn go_on(&mut self, heard: &mut Vec<Heard>, now: u64) -> Result<(), Cut> {
        if let Some(cause) = self.broken.take() {
            return Err(Cut::Broken(cause));
        }
        self.read(heard, now)?;
        if now >= self.goes_silent_at() {
            return Err(Cut::Silent);
        }
        self.ping_when_it_is_quiet(now).map_err(Cut::Broken)?;
        self.flush().map_err(Cut::Broken)
    }

    pub(super) fn turn(&mut self, now: u64) -> (Vec<Heard>, Option<Cut>) {
        let mut heard = Vec::new();
        let cut = self.go_on(&mut heard, now).err();
        if cut.is_some() {
            self.flush().unwrap_or_else(drop);
        }
        (heard, cut)
    }

    pub(super) fn send(&mut self, frame: Vec<u8>) -> Result<(), NotSent> {
        let sent = self.write(Message::Binary(frame.into()));
        match sent.and_then(|is_taken| self.flush().map(|()| is_taken)) {
            Ok(true) => Ok(()),
            Ok(false) => Err(NotSent::NoRoom),
            Err(cause) => {
                self.broken = Some(cause);
                Err(NotSent::NotConnected)
            }
        }
    }

    pub(super) fn close(mut self) {
        self.socket.close(None).unwrap_or_else(drop);
    }
}

impl AsFd for Connection {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.socket.get_ref().as_fd()
    }
}
