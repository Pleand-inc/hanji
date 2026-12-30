use std::fs;
use std::io;
use std::path::Path;
use std::thread;

use hanji_holder::carrier::NetworkWatch;
use hanji_system::Wakes;

use super::{Failure, PAUSE};

pub fn done_for_a_word() -> Option<Result<(), Failure>> {
    None
}

pub fn network_that_changes_at(path: &Path) -> io::Result<NetworkWatch> {
    let (changes, mut waker) = Wakes::pair()?;
    let path = path.to_owned();
    thread::spawn(move || {
        loop {
            if fs::remove_file(&path).is_ok() {
                waker.wake().unwrap_or_else(drop);
            }
            thread::sleep(PAUSE);
        }
    });
    Ok(NetworkWatch::over(changes))
}
