use std::io::{self, Read, Write};

use crossbeam_channel::{Receiver, Sender};

use super::queues::BYTES_OF_A_PIECE;

const BYTES_OF_A_LENGTH: usize = 4;
const THE_END: [u8; BYTES_OF_A_LENGTH] = [0; BYTES_OF_A_LENGTH];

fn next_piece(mut from: impl Read) -> Option<Vec<u8>> {
    let mut length = THE_END;
    from.read_exact(&mut length).ok()?;
    let length = usize::try_from(u32::from_le_bytes(length))
        .ok()
        .filter(|length| (1..=BYTES_OF_A_PIECE).contains(length))?;
    let mut piece = vec![0; length];
    from.read_exact(&mut piece).ok()?;
    Some(piece)
}

pub fn read_pieces(mut from: impl Read, pieces: &Sender<Vec<u8>>) {
    while let Some(piece) = next_piece(&mut from) {
        if pieces.send(piece).is_err() {
            return;
        }
    }
}

fn write_piece(mut to: impl Write, piece: &[u8]) -> io::Result<()> {
    let length = u32::try_from(piece.len()).map_err(io::Error::other)?;
    let mut frame = length.to_le_bytes().to_vec();
    frame.extend_from_slice(piece);
    to.write_all(&frame)
}

pub fn write_pieces(pieces: &Receiver<Vec<u8>>, mut to: impl Write) {
    for piece in pieces {
        if write_piece(&mut to, &piece).is_err() {
            return;
        }
    }
    to.write_all(&THE_END).unwrap_or_else(drop);
}
