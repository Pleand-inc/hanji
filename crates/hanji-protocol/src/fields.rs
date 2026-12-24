use crate::fault::{Fault, NotWritten};
use crate::versions::Versions;

pub fn array_at_the_start<const LENGTH: usize>(
    bytes: &[u8],
) -> Result<([u8; LENGTH], &[u8]), Fault> {
    let (first, rest) = bytes.split_first_chunk().ok_or(Fault::CutShort)?;
    Ok((*first, rest))
}

pub fn byte_at_the_start(bytes: &[u8]) -> Result<(u8, &[u8]), Fault> {
    let ([byte], rest) = array_at_the_start(bytes)?;
    Ok((byte, rest))
}

pub fn versions_at_the_start(bytes: &[u8]) -> Result<(Versions, &[u8]), Fault> {
    let (lowest, rest) = array_at_the_start(bytes)?;
    let (highest, rest) = array_at_the_start(rest)?;
    let versions = Versions {
        lowest: u16::from_le_bytes(lowest),
        highest: u16::from_le_bytes(highest),
    };
    if versions.lowest > versions.highest {
        return Err(Fault::LowestAboveHighest);
    }
    Ok((versions, rest))
}

pub fn text_at_the_start(bytes: &[u8]) -> Result<(String, &[u8]), Fault> {
    let (length, rest) = byte_at_the_start(bytes)?;
    let (text, rest) = rest
        .split_at_checked(usize::from(length))
        .ok_or(Fault::CutShort)?;
    let text = str::from_utf8(text).map_err(Fault::NotText)?;
    Ok((text.to_owned(), rest))
}

pub fn bytes_of_versions(versions: Versions) -> [u8; 4] {
    let [lowest, above_lowest] = versions.lowest.to_le_bytes();
    let [highest, above_highest] = versions.highest.to_le_bytes();
    [lowest, above_lowest, highest, above_highest]
}

pub fn text_with_its_length(text: &str) -> Result<Vec<u8>, NotWritten> {
    let Ok(length) = u8::try_from(text.len()) else {
        return Err(NotWritten::VersionTooLong(text.len()));
    };
    Ok([&[length], text.as_bytes()].concat())
}
