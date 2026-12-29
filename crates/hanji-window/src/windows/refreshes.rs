use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::Duration;

use hanji_configuration::pipe::told::Answer;
use winsafe::DwmFlush;

use crate::said::Said;

const TIME_OF_A_REFRESH: Duration = Duration::from_millis(16);

fn wait_for_a_refresh() {
    if DwmFlush().is_err() {
        thread::sleep(TIME_OF_A_REFRESH);
    }
}

#[must_use]
pub fn answers_after_a_refresh(to_the_app: Sender<Vec<u8>>) -> Sender<u32> {
    let (drawn, coming) = mpsc::channel();
    thread::spawn(move || {
        for number in coming {
            wait_for_a_refresh();
            let is_done = true;
            if let Ok(message) = Said::Drawn(Answer { number, is_done }).message() {
                to_the_app.send(message).unwrap_or_else(drop);
            }
        }
    });
    drawn
}
