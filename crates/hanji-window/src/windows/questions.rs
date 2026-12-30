use std::process;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::Duration;

use winsafe::{AtomStr, HWND};

const CLASS_OF_A_QUESTION: &str = "Credential Dialog Xaml Host";
const BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(100);

fn question_on_the_screen() -> Option<HWND> {
    HWND::FindWindow(Some(AtomStr::from_str(CLASS_OF_A_QUESTION)), None)
        .ok()
        .flatten()
        .filter(HWND::IsWindowVisible)
}

fn hanji_is_in_front() -> bool {
    HWND::GetForegroundWindow().is_some_and(|window| {
        let (_, process) = window.GetWindowThreadProcessId();
        process == process::id()
    })
}

fn bring_each_to_the_front_until(ended: &Receiver<()>) {
    let mut brought = None;
    while ended.recv_timeout(BETWEEN_TWO_LOOKS) == Err(RecvTimeoutError::Timeout) {
        let question = question_on_the_screen();
        if question == brought {
            continue;
        }
        if question
            .as_ref()
            .is_none_or(|question| hanji_is_in_front() && question.SetForegroundWindow())
        {
            brought = question;
        }
    }
}

pub fn brought_to_the_front() -> Sender<()> {
    let (goes_on, ended) = channel();
    thread::spawn(move || bring_each_to_the_front_until(&ended));
    goes_on
}
