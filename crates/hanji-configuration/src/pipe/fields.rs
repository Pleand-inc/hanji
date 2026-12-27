use crate::pipe::fault::Fault;
use crate::pipe::shape::{Point, Size};

fn array<const LENGTH: usize>(rest: &mut &[u8]) -> Result<[u8; LENGTH], Fault> {
    let bytes = *rest;
    let (first, after) = bytes.split_first_chunk().ok_or(Fault::EndsEarly)?;
    *rest = after;
    Ok(*first)
}

pub fn byte(rest: &mut &[u8]) -> Result<u8, Fault> {
    let [byte] = array(rest)?;
    Ok(byte)
}

pub fn number_of_2_bytes(rest: &mut &[u8]) -> Result<u16, Fault> {
    array(rest).map(u16::from_le_bytes)
}

pub fn number_of_4_bytes(rest: &mut &[u8]) -> Result<u32, Fault> {
    array(rest).map(u32::from_le_bytes)
}

pub fn number_of_8_bytes(rest: &mut &[u8]) -> Result<u64, Fault> {
    array(rest).map(u64::from_le_bytes)
}

pub fn length(rest: &mut &[u8]) -> Result<f32, Fault> {
    let length = array(rest).map(f32::from_le_bytes)?;
    if length.is_finite() {
        Ok(length)
    } else {
        Err(Fault::NotFinite)
    }
}

pub fn flag(rest: &mut &[u8]) -> Result<bool, Fault> {
    match byte(rest)? {
        0 => Ok(false),
        1 => Ok(true),
        other => Err(Fault::NotAValue(other)),
    }
}

pub fn text(rest: &mut &[u8]) -> Result<String, Fault> {
    let named = number_of_4_bytes(rest)?;
    text_of(usize::try_from(named).ok(), rest)
}

pub fn short_text(rest: &mut &[u8]) -> Result<String, Fault> {
    let named = number_of_2_bytes(rest)?;
    text_of(Some(usize::from(named)), rest)
}

fn text_of(length: Option<usize>, rest: &mut &[u8]) -> Result<String, Fault> {
    let bytes = *rest;
    let (text, after) = length
        .and_then(|length| bytes.split_at_checked(length))
        .ok_or(Fault::EndsEarly)?;
    *rest = after;
    str::from_utf8(text)
        .map(str::to_owned)
        .map_err(Fault::NotText)
}

pub fn texts(rest: &mut &[u8]) -> Result<Vec<String>, Fault> {
    let count = number_of_2_bytes(rest)?;
    (0..count).map(|_| text(rest)).collect()
}

pub fn point(rest: &mut &[u8]) -> Result<Point, Fault> {
    Ok(Point {
        x: length(rest)?,
        y: length(rest)?,
    })
}

pub fn size(rest: &mut &[u8]) -> Result<Size, Fault> {
    Ok(Size {
        width: length(rest)?,
        height: length(rest)?,
    })
}
