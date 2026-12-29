#![cfg(test)]

use std::time::{Duration, Instant};

use hanji_configuration::pipe::told::{Answer, Clipboard};
use hanji_window::errands::{Errand, Errands};
use hanji_window::said::Said;

const JUST_BEFORE_THE_END: Duration = Duration::from_millis(199);
const THE_END: Duration = Duration::from_millis(200);

fn write(number: u32) -> Errand {
    Errand::Write {
        number,
        text: "copied".to_owned(),
    }
}

fn read(question: u32) -> Errand {
    Errand::Read {
        question,
        most_bytes: 100,
    }
}

fn written(number: u32, is_done: bool) -> Said {
    Said::ClipboardWritten(Answer { number, is_done })
}

fn that_wait(errands: impl IntoIterator<Item = Errand>, came: Instant) -> Errands {
    let mut waiting = Errands::default();
    for errand in errands {
        waiting.add(errand, came);
    }
    waiting
}

#[test]
fn an_errand_that_reaches_the_clipboard_is_answered_at_once_and_is_done() {
    let came = Instant::now();
    let mut errands = that_wait([write(7)], came);
    assert!(!errands.are_done());
    let answer = errands.answer_the_first(came, |errand| {
        assert_eq!(*errand, write(7));
        Some(written(7, true))
    });
    assert_eq!(answer, Some(written(7, true)));
    assert!(errands.are_done());
}

#[test]
fn an_errand_that_does_not_reach_the_clipboard_waits_for_the_next_try() {
    let came = Instant::now();
    let mut errands = that_wait([write(7)], came);
    let now = came + JUST_BEFORE_THE_END;
    assert_eq!(errands.answer_the_first(now, |_| None), None);
    assert!(!errands.are_done());
    let answer = errands.answer_the_first(now, |_| Some(written(7, true)));
    assert_eq!(answer, Some(written(7, true)));
}

#[test]
fn the_last_try_after_200_ms_still_counts() {
    let came = Instant::now();
    let mut errands = that_wait([write(7)], came);
    let answer = errands.answer_the_first(came + THE_END, |_| Some(written(7, true)));
    assert_eq!(answer, Some(written(7, true)));
}

#[test]
fn a_write_is_given_up_after_200_ms_as_not_written() {
    let came = Instant::now();
    let mut errands = that_wait([write(7)], came);
    let answer = errands.answer_the_first(came + THE_END, |_| None);
    assert_eq!(answer, Some(written(7, false)));
    assert!(errands.are_done());
}

#[test]
fn a_read_is_given_up_after_200_ms_as_a_clipboard_of_neither() {
    let came = Instant::now();
    let mut errands = that_wait([read(8)], came);
    let answer = errands.answer_the_first(came + THE_END, |_| None);
    let expected = Said::Clipboard {
        question: 8,
        holds: Clipboard::NeitherTextNorFiles,
    };
    assert_eq!(answer, Some(expected));
    assert!(errands.are_done());
}

#[test]
fn errands_are_run_in_the_order_in_which_they_came() {
    let came = Instant::now();
    let mut errands = that_wait([write(7), read(8)], came);
    let mut run = Vec::new();
    for is_open in [false, true, true] {
        errands.answer_the_first(came, |errand| {
            run.push(errand.clone());
            is_open.then(|| written(0, true))
        });
    }
    assert_eq!(run, [write(7), write(7), read(8)]);
    assert!(errands.are_done());
}

#[test]
fn an_errand_that_came_later_is_tried_for_its_own_200_ms() {
    let came = Instant::now();
    let mut errands = that_wait([write(7)], came);
    errands.add(write(9), came + JUST_BEFORE_THE_END);
    let now = came + THE_END;
    let first = errands.answer_the_first(now, |_| None);
    assert_eq!(first, Some(written(7, false)));
    assert_eq!(errands.answer_the_first(now, |_| None), None);
}
