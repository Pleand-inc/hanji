#![cfg(test)]

use std::env;
use std::fs::File;
use std::thread;
use std::time::{Duration, Instant};

use hanji_window::clipboard::text_in;
use winsafe::guard::CloseClipboardGuard;
use winsafe::prelude::Handle;
use winsafe::{HWND, co};

const FILE_OF_THE_ONE_CLIPBOARD: &str = "hanji-clipboard-of-the-tests";
const LONGEST_WAIT: Duration = Duration::from_secs(10);
const PAUSE: Duration = Duration::from_millis(5);

pub fn alone_at_the_clipboard() -> File {
    let clipboard = File::create(env::temp_dir().join(FILE_OF_THE_ONE_CLIPBOARD)).unwrap();
    clipboard.lock().unwrap();
    clipboard
}

pub fn held_open() -> CloseClipboardGuard {
    let start = Instant::now();
    loop {
        match HWND::NULL.OpenClipboard() {
            Ok(clipboard) => return clipboard,
            Err(cause) => assert!(start.elapsed() < LONGEST_WAIT, "{cause}"),
        }
        thread::sleep(PAUSE);
    }
}

pub fn put(contents: &[(co::CF, &[u8])]) {
    let clipboard = held_open();
    clipboard.EmptyClipboard().unwrap();
    for (format, bytes) in contents {
        clipboard.SetClipboardData(*format, bytes).unwrap();
    }
}

pub fn holds_files() -> bool {
    held_open().GetClipboardData(co::CF::HDROP).is_ok()
}

pub fn text_now() -> Option<String> {
    let bytes = held_open().GetClipboardData(co::CF::UNICODETEXT);
    bytes.ok().map(|bytes| text_in(&bytes))
}
