#![cfg(test)]

use std::time::Duration;

use hanji_system::{Awaited, Endpoint, Interests, Ready, Received, Waiting};

const LONGEST_WAIT: Duration = Duration::from_secs(20);
const BYTES_AT_ONCE: usize = 4_096;

fn once_ready(interests: &Interests, longest: Duration) -> Ready {
    Waiting::new()
        .unwrap()
        .until_one_is_ready(interests, Some(longest))
        .unwrap()
}

pub fn is_readable_within(source: &impl Awaited, longest: Duration) -> bool {
    let mut interests = Interests::default();
    interests.wait_to_read(source);
    once_ready(&interests, longest).reads(source)
}

pub fn becomes_readable(source: &impl Awaited) -> bool {
    is_readable_within(source, LONGEST_WAIT)
}

pub fn is_writable_within(target: &impl Awaited, longest: Duration) -> bool {
    let mut interests = Interests::default();
    interests.wait_to_write(target);
    once_ready(&interests, longest).writes(target)
}

fn fill(endpoint: &mut Endpoint) {
    while endpoint.send(&[0; BYTES_AT_ONCE]).unwrap() > 0 {}
}

#[test]
fn only_the_source_that_got_something_is_ready() {
    let (quiet, _its_other_end) = Endpoint::pair().unwrap();
    let (told, mut tells) = Endpoint::pair().unwrap();
    assert_eq!(tells.send(b"a").unwrap(), 1);
    let mut interests = Interests::default();
    interests.wait_to_read(&quiet);
    let mut of_another_part = Interests::default();
    of_another_part.wait_to_read(&told);
    interests.extend(of_another_part);
    let ready = once_ready(&interests, LONGEST_WAIT);
    assert!(ready.reads(&told));
    assert!(!ready.reads(&quiet));
    assert!(!ready.writes(&told));
}

#[test]
fn an_endpoint_is_ready_to_write_when_it_has_room_and_not_before() {
    let (mut writes, mut reads) = Endpoint::pair().unwrap();
    fill(&mut writes);
    assert!(!is_writable_within(&writes, Duration::ZERO));
    let mut buffer = [0; BYTES_AT_ONCE];
    while matches!(reads.receive(&mut buffer).unwrap(), Received::Bytes(_)) {}
    assert!(is_writable_within(&writes, LONGEST_WAIT));
}

#[test]
fn an_endpoint_that_was_read_in_part_is_still_ready() {
    let (mut reads, mut writes) = Endpoint::pair().unwrap();
    assert_eq!(writes.send(b"ab").unwrap(), 2);
    assert_eq!(reads.receive(&mut [0]).unwrap(), Received::Bytes(1));
    assert!(is_readable_within(&reads, Duration::ZERO));
}

#[test]
fn an_endpoint_tells_what_came_that_nothing_waits_and_that_the_other_end_left() {
    let (mut reads, mut writes) = Endpoint::pair().unwrap();
    let mut buffer = [0; BYTES_AT_ONCE];
    assert_eq!(reads.receive(&mut buffer).unwrap(), Received::NothingYet);
    assert_eq!(writes.send(b"ab").unwrap(), 2);
    assert_eq!(reads.receive(&mut buffer).unwrap(), Received::Bytes(2));
    assert_eq!(&buffer[..2], b"ab");
    drop(writes);
    assert!(becomes_readable(&reads));
    assert_eq!(reads.receive(&mut buffer).unwrap(), Received::TheEnd);
}
