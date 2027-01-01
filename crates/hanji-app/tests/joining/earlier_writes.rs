#![cfg(test)]

use std::fs;
use std::iter::repeat_with;
use std::path::Path;
use std::sync::mpsc::channel;
use std::time::Duration;

use notify::{Event, RecursiveMode, Watcher, recommended_watcher};

const LAST_WRITE: &str = "last-write";
const LONGEST_WAIT_TO_BE_TOLD: Duration = Duration::from_secs(30);

pub fn wait_until_the_earlier_writes_are_told(folder: &Path) {
    let (sender, events) = channel();
    let mut watcher = recommended_watcher(move |event: notify::Result<Event>| {
        sender.send(event).unwrap_or_else(drop);
    })
    .unwrap();
    watcher.watch(folder, RecursiveMode::NonRecursive).unwrap();
    let last_write = folder.join(LAST_WRITE);
    fs::write(&last_write, "").unwrap();
    let mut told = repeat_with(|| {
        events
            .recv_timeout(LONGEST_WAIT_TO_BE_TOLD)
            .unwrap()
            .unwrap()
    });
    let is_told = told.any(|event| event.paths.iter().any(|path| path.ends_with(LAST_WRITE)));
    assert!(is_told);
    fs::remove_file(last_write).unwrap();
}
