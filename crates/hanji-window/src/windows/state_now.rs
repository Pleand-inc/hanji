use winsafe::{GetCurrentThreadId, GetGUIThreadInfo, HWND, co};

use super::placing::{Failure, dots_now, picture_now};
use crate::state_in_windows::Part;

pub fn state_now(window: &HWND) -> Result<[Part; 6], Failure> {
    let of_the_thread = GetGUIThreadInfo(GetCurrentThreadId())?;
    let in_front = HWND::GetForegroundWindow();
    let is_shown = window.IsWindowVisible() && !window.IsIconic();
    Ok([
        Part::TheMouse {
            is_here: of_the_thread.hwndCapture == *window,
        },
        Part::AMenu {
            is_open: of_the_thread.flags.has(co::GUI::INMENUMODE),
        },
        Part::TheKeyboard {
            is_here: in_front.is_some_and(|in_front| in_front == *window),
        },
        Part::TheDotsOfAnInch(dots_now(window)?),
        Part::ThePicture(is_shown.then(|| picture_now(window)).transpose()?),
        Part::ADrag {
            goes_on: of_the_thread.flags.has(co::GUI::INMOVESIZE),
        },
    ])
}
