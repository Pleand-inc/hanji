#![cfg(test)]

use std::io::{PipeReader, PipeWriter, Read, Write, pipe};
use std::os::fd::OwnedFd;
use std::time::Duration;

use hanji_app::pipe::ends::{Ends, Failure};
use hanji_app::pipe::waiting::Waiting;
use hanji_configuration::pipe::told::Told;

const MORE_THAN_A_PIPE_HOLDS: usize = 1_000_000;
const LONGEST_WAIT: Duration = Duration::from_secs(5);
const CHOSEN_7: [u8; 9] = [5, 0, 0, 0, 9, 7, 0, 0, 0];

struct Window {
    tells: PipeWriter,
    hears: PipeReader,
}

fn a_window_and_the_ends_of_the_app() -> (Window, Ends) {
    let (from_the_window, tells) = pipe().unwrap();
    let (hears, to_the_window) = pipe().unwrap();
    let ends = Ends::over(OwnedFd::from(from_the_window), OwnedFd::from(to_the_window)).unwrap();
    (Window { tells, hears }, ends)
}

#[test]
fn a_message_is_read_while_a_write_waits() {
    let (mut window, mut ends) = a_window_and_the_ends_of_the_app();
    ends.tell(&vec![1; MORE_THAN_A_PIPE_HOLDS]);
    ends.move_what_can_move().unwrap();
    assert!(ends.bytes_that_wait() > 0);
    window.tells.write_all(&CHOSEN_7).unwrap();
    ends.move_what_can_move().unwrap();
    assert_eq!(ends.told().unwrap(), Some(Told::Chosen(7)));
    assert!(ends.bytes_that_wait() > 0);
}

#[test]
fn what_waited_is_written_whole_and_in_order_once_the_window_reads() {
    let (mut window, mut ends) = a_window_and_the_ends_of_the_app();
    let told: Vec<u8> = (0..=250).cycle().take(MORE_THAN_A_PIPE_HOLDS).collect();
    ends.tell(&told);
    let mut heard: Vec<u8> = Vec::new();
    while heard.len() < told.len() {
        ends.move_what_can_move().unwrap();
        let mut buffer = vec![0; 4_096];
        let count = window.hears.read(&mut buffer).unwrap();
        heard.extend(&buffer[..count]);
    }
    assert!(heard == told);
    assert_eq!(ends.bytes_that_wait(), 0);
}

#[test]
fn the_wait_ends_when_the_window_tells_something() {
    let (mut window, mut ends) = a_window_and_the_ends_of_the_app();
    window.tells.write_all(&CHOSEN_7).unwrap();
    let waiting = Waiting::new().unwrap();
    waiting
        .until_one_is_ready(&ends.interests().unwrap(), None)
        .unwrap();
    ends.move_what_can_move().unwrap();
    assert_eq!(ends.told().unwrap(), Some(Told::Chosen(7)));
}

#[test]
fn the_wait_ends_when_a_write_has_room() {
    let (window, mut ends) = a_window_and_the_ends_of_the_app();
    ends.tell(&CHOSEN_7);
    let waiting = Waiting::new().unwrap();
    waiting
        .until_one_is_ready(&ends.interests().unwrap(), None)
        .unwrap();
    ends.move_what_can_move().unwrap();
    assert_eq!(ends.bytes_that_wait(), 0);
    drop(window);
}

#[test]
fn the_wait_ends_after_its_longest_time() {
    let (window, ends) = a_window_and_the_ends_of_the_app();
    let waiting = Waiting::new().unwrap();
    waiting
        .until_one_is_ready(&ends.interests().unwrap(), Some(Duration::from_millis(10)))
        .unwrap();
    assert!(!ends.is_ended());
    drop(window);
}

#[test]
fn the_end_of_the_window_ends_both_ways_of_the_pipe() {
    let (window, mut ends) = a_window_and_the_ends_of_the_app();
    let Window { tells, hears } = window;
    drop(tells);
    let waiting = Waiting::new().unwrap();
    waiting
        .until_one_is_ready(&ends.interests().unwrap(), Some(LONGEST_WAIT))
        .unwrap();
    ends.move_what_can_move().unwrap();
    assert!(ends.is_ended());
    drop(hears);

    let (window, mut ends) = a_window_and_the_ends_of_the_app();
    let Window { tells, hears } = window;
    drop(hears);
    ends.tell(&CHOSEN_7);
    ends.move_what_can_move().unwrap();
    assert!(ends.is_ended());
    drop(tells);
}

#[test]
fn a_message_that_cannot_be_read_is_a_failure() {
    let (mut window, mut ends) = a_window_and_the_ends_of_the_app();
    window.tells.write_all(&[1, 0, 0, 0, 99]).unwrap();
    ends.move_what_can_move().unwrap();
    assert!(matches!(ends.told(), Err(Failure::Misunderstood(_))));
}
