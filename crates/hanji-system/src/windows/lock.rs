use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;

use super::files::close_file_to_others;
use crate::Failure;

#[derive(Debug)]
pub struct Lock {
    _held_until_it_is_dropped: File,
}

impl Lock {
    pub fn take(path: &Path) -> Result<Self, Failure> {
        let file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(Failure::HeldByAnother),
            Err(TryLockError::Error(cause)) => return Err(cause.into()),
        }
        close_file_to_others(path)?;
        Ok(Self {
            _held_until_it_is_dropped: file,
        })
    }
}
