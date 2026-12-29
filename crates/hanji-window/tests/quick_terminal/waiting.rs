#![cfg(test)]

use std::time::{Duration, Instant};

use hanji_window::quick_terminal::waiting::{KeysStruckBefore, PressesAfterTheKeysBefore};

fn after(start: Instant, milliseconds: u64) -> Instant {
    start
        .checked_add(Duration::from_millis(milliseconds))
        .unwrap()
}

fn one_press_at(start: Instant) -> PressesAfterTheKeysBefore {
    let mut presses = PressesAfterTheKeysBefore::default();
    presses.add(start);
    presses
}

#[test]
fn a_press_waits_while_a_key_that_was_struck_before_it_waits() {
    let start = Instant::now();
    let mut presses = one_press_at(start);
    let while_one_waits =
        presses.take_those_that_may_go(KeysStruckBefore::StillWait, after(start, 199));
    assert_eq!((while_one_waits, presses.is_one_waiting()), (0, true));
    let when_they_have_gone =
        presses.take_those_that_may_go(KeysStruckBefore::HaveGone, after(start, 199));
    assert_eq!((when_they_have_gone, presses.is_one_waiting()), (1, false));
}

#[test]
fn a_press_before_which_no_key_waits_goes_at_once() {
    let start = Instant::now();
    let mut presses = one_press_at(start);
    assert_eq!(
        presses.take_those_that_may_go(KeysStruckBefore::HaveGone, start),
        1
    );
}

#[test]
fn a_press_goes_at_the_end_of_the_longest_wait_though_a_key_still_waits() {
    let start = Instant::now();
    let mut presses = one_press_at(start);
    assert_eq!(
        presses.take_those_that_may_go(KeysStruckBefore::StillWait, after(start, 200)),
        1
    );
}

#[test]
fn the_longest_wait_counts_from_the_first_press_that_waits() {
    let start = Instant::now();
    let mut presses = one_press_at(start);
    presses.add(after(start, 150));
    assert_eq!(
        presses.take_those_that_may_go(KeysStruckBefore::StillWait, after(start, 200)),
        2
    );
}

#[test]
fn presses_that_went_go_once_and_the_next_one_waits_anew() {
    let start = Instant::now();
    let mut presses = one_press_at(start);
    presses.add(start);
    assert_eq!(
        presses.take_those_that_may_go(KeysStruckBefore::HaveGone, start),
        2
    );
    assert_eq!(
        presses.take_those_that_may_go(KeysStruckBefore::HaveGone, start),
        0
    );
    presses.add(after(start, 300));
    assert_eq!(
        presses.take_those_that_may_go(KeysStruckBefore::StillWait, after(start, 400)),
        0
    );
}
