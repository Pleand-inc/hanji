use std::io::{self, ErrorKind, Read, Write};

use crossbeam_channel::{Receiver, Sender, TryRecvError, TrySendError, bounded};

use crate::{Failure, Received};

pub const BYTES_OF_A_PIECE: usize = 16 * 1_024;
const MOST_PIECES: usize = 16;

pub fn queue() -> (Sender<Vec<u8>>, Receiver<Vec<u8>>) {
    bounded(MOST_PIECES)
}

#[derive(Debug)]
pub struct Arriving {
    pub pieces: Receiver<Vec<u8>>,
    read_ahead: Vec<u8>,
}

impl Arriving {
    pub fn from(pieces: Receiver<Vec<u8>>) -> Self {
        Self {
            pieces,
            read_ahead: Vec::new(),
        }
    }

    pub fn holds_bytes(&self) -> bool {
        !self.read_ahead.is_empty()
    }

    pub fn receive(&mut self, buffer: &mut [u8]) -> Received {
        if self.read_ahead.is_empty() {
            match self.pieces.try_recv() {
                Ok(piece) => self.read_ahead = piece,
                Err(TryRecvError::Empty) => return Received::NothingYet,
                Err(TryRecvError::Disconnected) => return Received::TheEnd,
            }
        }
        let count = buffer.len().min(self.read_ahead.len());
        for (place, byte) in buffer.iter_mut().zip(self.read_ahead.drain(..count)) {
            *place = byte;
        }
        Received::Bytes(count)
    }
}

#[derive(Debug)]
pub struct Leaving {
    pub room: Sender<Vec<u8>>,
}

impl Leaving {
    pub fn send(&self, bytes: &[u8]) -> Result<usize, Failure> {
        let count = bytes.len().min(BYTES_OF_A_PIECE);
        let piece = bytes.get(..count).unwrap_or_default();
        if piece.is_empty() {
            return Ok(0);
        }
        match self.room.try_send(piece.to_vec()) {
            Ok(()) => Ok(count),
            Err(TrySendError::Full(_)) => Ok(0),
            Err(TrySendError::Disconnected(_)) => {
                Err(io::Error::from(ErrorKind::BrokenPipe).into())
            }
        }
    }
}

pub fn read_to_the_end(mut from: impl Read, mut takes: impl FnMut(Vec<u8>) -> bool) {
    let mut room = vec![0; BYTES_OF_A_PIECE];
    loop {
        match from.read(&mut room) {
            Err(cause) if cause.kind() == ErrorKind::Interrupted => {}
            Ok(0) | Err(_) => return,
            Ok(count) => {
                if !takes(room.get(..count).unwrap_or_default().to_vec()) {
                    return;
                }
            }
        }
    }
}

pub fn write_what_comes(pieces: &Receiver<Vec<u8>>, mut to: impl Write) {
    for piece in pieces {
        if to.write_all(&piece).and_then(|()| to.flush()).is_err() {
            return;
        }
    }
}
