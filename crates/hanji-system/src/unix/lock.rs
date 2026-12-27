use std::fs::{File, OpenOptions};
use std::io;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use rustix::fs::{FlockOperation, flock};
use rustix::io::Errno;

use crate::Failure;

const FOR_ITS_USER_ALONE: u32 = 0o600;

#[derive(Debug)]
pub struct Lock {
    pub(super) file: File,
}

impl Lock {
    pub fn take(path: &Path) -> Result<Self, Failure> {
        let file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(FOR_ITS_USER_ALONE)
            .open(path)?;
        match flock(&file, FlockOperation::NonBlockingLockExclusive) {
            Ok(()) => Ok(Self { file }),
            Err(Errno::WOULDBLOCK) => Err(Failure::HeldByAnother),
            Err(cause) => Err(io::Error::from(cause).into()),
        }
    }
}
