#![cfg(test)]

use winsafe::{AttachThreadInput, GetCurrentThreadId, HCURSOR, co};

use super::shapes::{address_of, window_under_the_pointer};
use super::stage::wait_until;

fn address_of_the_cursor_shown() -> Option<usize> {
    let (thread, _) = window_under_the_pointer()?.GetWindowThreadProcessId();
    let own = GetCurrentThreadId();
    AttachThreadInput(own, thread, true).ok()?;
    let shown = HCURSOR::GetCursor().map(|cursor| cursor.ptr().addr());
    AttachThreadInput(own, thread, false).unwrap();
    shown
}

pub fn until_windows_shows(cursor: co::IDC) {
    let awaited = Some(address_of(cursor));
    let mut shown = None;
    let is_shown = wait_until(|| {
        shown = address_of_the_cursor_shown();
        shown == awaited
    });
    assert!(is_shown, "{cursor:?} is {awaited:?}, shown is {shown:?}");
}
