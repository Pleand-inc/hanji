#![cfg(test)]

use std::sync::{Mutex, MutexGuard, PoisonError};

static MEMORY: Mutex<()> = Mutex::new(());

pub fn for_this_test_alone() -> MutexGuard<'static, ()> {
    MEMORY.lock().unwrap_or_else(PoisonError::into_inner)
}
