use postcard::ser_flavors::Size;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::fault::{Fault, NotWritten};
use crate::frame::framed;

pub fn read<Body: DeserializeOwned>(bytes: &[u8]) -> Result<Body, Fault> {
    let (body, rest) = field_at_the_start(bytes)?;
    nothing_is_left(rest)?;
    Ok(body)
}

pub fn field_at_the_start<Field: DeserializeOwned>(bytes: &[u8]) -> Result<(Field, &[u8]), Fault> {
    postcard::take_from_bytes(bytes).map_err(Fault::Body)
}

pub fn borrowed_text_at_the_start(bytes: &[u8]) -> Result<(&str, &[u8]), Fault> {
    postcard::take_from_bytes(bytes).map_err(Fault::Body)
}

pub fn last_bytes(bytes: &[u8]) -> Result<Vec<u8>, Fault> {
    let (last, rest) = postcard::take_from_bytes::<&[u8]>(bytes).map_err(Fault::Body)?;
    nothing_is_left(rest)?;
    Ok(last.to_vec())
}

pub fn nothing_is_left(rest: &[u8]) -> Result<(), Fault> {
    if rest.is_empty() {
        Ok(())
    } else {
        Err(Fault::LeftOver(rest.len()))
    }
}

pub fn written<Body: Serialize>(kind: u8, body: &Body) -> Result<Vec<u8>, NotWritten> {
    let bytes = postcard::to_allocvec(body).map_err(NotWritten::Body)?;
    framed(kind, &bytes)
}

pub fn count_of_bytes<Body: Serialize>(body: &Body) -> Result<usize, NotWritten> {
    postcard::serialize_with_flavor(body, Size::default()).map_err(NotWritten::Body)
}
