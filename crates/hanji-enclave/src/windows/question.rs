use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread;
use std::time::Duration;

use winsafe::{AtomStr, HWND};

const CLASS_OF_THE_WINDOW_OF_THE_QUESTION: &str = "Credential Dialog Xaml Host";
const BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(100);

fn is_brought_to_the_front() -> bool {
    let class = AtomStr::from_str(CLASS_OF_THE_WINDOW_OF_THE_QUESTION);
    HWND::FindWindow(Some(class), None)
        .ok()
        .flatten()
        .is_some_and(|question| question.SetForegroundWindow())
}

fn bring_it_to_the_front_until(answered: &Receiver<()>) {
    while answered.recv_timeout(BETWEEN_TWO_LOOKS) == Err(RecvTimeoutError::Timeout) {
        if is_brought_to_the_front() {
            return;
        }
    }
}

pub fn in_front<T>(asks: impl FnOnce() -> T) -> T {
    let (asking, answered) = channel::<()>();
    let brings = thread::spawn(move || bring_it_to_the_front_until(&answered));
    let answer = asks();
    drop(asking);
    brings.join().unwrap_or_else(drop);
    answer
}
