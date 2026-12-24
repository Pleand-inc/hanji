use crate::fault::{Fault, NotWritten};
use crate::rules::is_a_length;

pub use crate::rules::MOST_BYTES_OF_A_MESSAGE;

pub const BYTES_OF_THE_LENGTH: usize = 4;

pub fn length_in(bytes: [u8; BYTES_OF_THE_LENGTH]) -> Result<usize, Fault> {
    let named = u32::from_le_bytes(bytes);
    match usize::try_from(named) {
        Ok(length) if is_a_length(length) => Ok(length),
        Ok(_) | Err(_) => Err(Fault::Size(named)),
    }
}

type WhenComplete<Parts> = Result<Option<Parts>, Fault>;

pub fn message_at_the_start(buffer: &[u8]) -> WhenComplete<(&[u8], &[u8])> {
    let Some((length, after)) = buffer.split_first_chunk() else {
        return Ok(None);
    };
    Ok(after.split_at_checked(length_in(*length)?))
}

pub(crate) fn kind_and_body(message: &[u8]) -> Result<(u8, &[u8]), Fault> {
    let (kind, body) = message.split_first().ok_or(Fault::Size(0))?;
    Ok((*kind, body))
}

pub(crate) fn framed(kind: u8, body: &[u8]) -> Result<Vec<u8>, NotWritten> {
    let length = body.len() + 1;
    match u32::try_from(length) {
        Ok(named) if length <= MOST_BYTES_OF_A_MESSAGE => {
            Ok([named.to_le_bytes().as_slice(), &[kind], body].concat())
        }
        Ok(_) | Err(_) => Err(NotWritten::TooLong(length)),
    }
}
