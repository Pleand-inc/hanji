use crate::pipe::fault::{Fault, NotWritten};

pub const MOST_BYTES_OF_A_MESSAGE: usize = 16_777_216;

pub fn framed(kind: u8, body: &[u8]) -> Result<Vec<u8>, NotWritten> {
    let length = body.len() + 1;
    match u32::try_from(length) {
        Ok(named) if length <= MOST_BYTES_OF_A_MESSAGE => {
            Ok([named.to_le_bytes().as_slice(), &[kind], body].concat())
        }
        Ok(_) | Err(_) => Err(NotWritten::MessageTooLong(length)),
    }
}

#[derive(Debug, Default)]
pub struct Incoming {
    bytes: Vec<u8>,
    taken: usize,
}

impl Incoming {
    pub fn add(&mut self, bytes: &[u8]) {
        drop(self.bytes.drain(..self.taken.min(self.bytes.len())));
        self.taken = 0;
        self.bytes.extend(bytes);
    }

    pub fn message(&mut self) -> Result<Option<Vec<u8>>, Fault> {
        let waiting = self.bytes.get(self.taken..).unwrap_or_default();
        let Some((length, after)) = waiting.split_first_chunk() else {
            return Ok(None);
        };
        let length = length_in(*length)?;
        let Some(message) = after.get(..length) else {
            return Ok(None);
        };
        let message = message.to_vec();
        self.taken += size_of::<u32>() + length;
        Ok(Some(message))
    }
}

fn length_in(bytes: [u8; size_of::<u32>()]) -> Result<usize, Fault> {
    let named = u32::from_le_bytes(bytes);
    usize::try_from(named)
        .ok()
        .filter(|length| (1..=MOST_BYTES_OF_A_MESSAGE).contains(length))
        .ok_or(Fault::Length(named))
}
