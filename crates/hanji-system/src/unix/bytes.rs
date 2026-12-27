use std::io::{ErrorKind, Read, Write};

use crate::{Failure, Received};

pub fn received_from(source: &mut impl Read, buffer: &mut [u8]) -> Result<Received, Failure> {
    loop {
        match source.read(buffer) {
            Ok(0) => return Ok(Received::TheEnd),
            Ok(count) => return Ok(Received::Bytes(count)),
            Err(cause) if cause.kind() == ErrorKind::Interrupted => {}
            Err(cause) if cause.kind() == ErrorKind::WouldBlock => return Ok(Received::NothingYet),
            Err(cause) => return Err(cause.into()),
        }
    }
}

pub fn sent_to(target: &mut impl Write, bytes: &[u8]) -> Result<usize, Failure> {
    loop {
        match target.write(bytes) {
            Ok(count) => return Ok(count),
            Err(cause) if cause.kind() == ErrorKind::Interrupted => {}
            Err(cause) if cause.kind() == ErrorKind::WouldBlock => return Ok(0),
            Err(cause) => return Err(cause.into()),
        }
    }
}
