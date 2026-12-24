use crate::reader::LIMIT_OF_A_STRING;
use crate::refusal::Refusal;
use crate::state::{PartOfTheState, StateWriter, demand, line_of_at_most};

const START_OF_AN_ADDRESS: &[u8] = b"file://";
const START_OF_A_PATH: char = '/';
const MOST_BYTES_OF_A_PATH: usize = 1_024;
const SHORTEST_SEQUENCE_AROUND_A_HOST_AND_A_PATH: &[u8] = b"\x1B]7;file://\x07";
const MOST_BYTES_OF_A_HOST_AND_A_PATH: usize =
    LIMIT_OF_A_STRING - SHORTEST_SEQUENCE_AROUND_A_HOST_AND_A_PATH.len();

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Directory {
    host: String,
    path: String,
}

impl Directory {
    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }

    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }
}

impl PartOfTheState for Directory {
    fn write_to(&self, state: &mut StateWriter) {
        state.put_with_the_length(self.host.as_bytes());
        state.put_with_the_length(self.path.as_bytes());
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let host = line_of_at_most(state, MOST_BYTES_OF_A_HOST_AND_A_PATH)?;
        let path = line_of_at_most(state, MOST_BYTES_OF_A_PATH)?;
        demand(host.len() + path.len() <= MOST_BYTES_OF_A_HOST_AND_A_PATH)?;
        demand(path.starts_with(START_OF_A_PATH))?;
        Ok(Self { host, path })
    }
}

pub fn directory_in(address: &[u8]) -> Result<Directory, Refusal> {
    let (host, path) = address
        .strip_prefix(START_OF_AN_ADDRESS)
        .and_then(host_and_path)
        .ok_or(Refusal::NotTaken)?;
    let directory = Directory {
        host: decoded(host)?,
        path: decoded(path)?,
    };
    if directory.path.len() > MOST_BYTES_OF_A_PATH {
        return Err(Refusal::NotTaken);
    }
    Ok(directory)
}

fn host_and_path(rest: &[u8]) -> Option<(&[u8], &[u8])> {
    let end_of_the_host = rest.iter().position(|byte| *byte == b'/')?;
    rest.split_at_checked(end_of_the_host)
}

fn decoded(part: &[u8]) -> Result<String, Refusal> {
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(part.len())?;
    let mut rest = part;
    while let Some((byte, after)) = rest.split_first() {
        if *byte == b'%' {
            let [high, low, after @ ..] = after else {
                return Err(Refusal::NotTaken);
            };
            bytes.push(value_of(*high)? * 16 + value_of(*low)?);
            rest = after;
        } else {
            bytes.push(*byte);
            rest = after;
        }
    }
    match String::from_utf8(bytes) {
        Ok(text) if !text.contains(char::is_control) => Ok(text),
        Ok(_) | Err(_) => Err(Refusal::NotTaken),
    }
}

fn value_of(digit: u8) -> Result<u8, Refusal> {
    match digit {
        b'0'..=b'9' => Ok(digit - b'0'),
        b'A'..=b'F' => Ok(digit - b'A' + 10),
        b'a'..=b'f' => Ok(digit - b'a' + 10),
        _ => Err(Refusal::NotTaken),
    }
}
