use serde::Serialize;

use crate::body::count_of_bytes;
use crate::fault::NotWritten;
use crate::frame::MOST_BYTES_OF_A_MESSAGE;

pub const MOST_BYTES_OF_A_PART: usize = 65_536;

const BYTES_KEPT_FOR_WHAT_STANDS_BESIDE_A_ROW: usize = 1_024;
pub const MOST_BYTES_OF_A_ROW: usize =
    MOST_BYTES_OF_A_MESSAGE - BYTES_KEPT_FOR_WHAT_STANDS_BESIDE_A_ROW;

pub fn in_parts<Thing: Serialize>(things: Vec<Thing>) -> Result<Vec<Vec<Thing>>, NotWritten> {
    let mut parts = Vec::new();
    let mut part = Vec::new();
    let mut used = 0;
    for thing in things {
        let more = count_of_bytes(&thing)?;
        if !part.is_empty() && used + more > MOST_BYTES_OF_A_PART {
            parts.push(std::mem::take(&mut part));
            used = 0;
        }
        used += more;
        part.push(thing);
    }
    parts.push(part);
    Ok(parts)
}

pub fn those_that_fit<Thing: Serialize>(
    things: impl IntoIterator<Item = Thing>,
    most_bytes: usize,
) -> Result<Vec<Thing>, NotWritten> {
    let mut fitting = Vec::new();
    let mut used = 0;
    for thing in things {
        used += count_of_bytes(&thing)?;
        if !fitting.is_empty() && used > most_bytes {
            break;
        }
        fitting.push(thing);
    }
    Ok(fitting)
}
