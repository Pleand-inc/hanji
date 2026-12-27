use std::io::pipe;
use std::time::Duration;

use hanji_system::{ReadingEnd, Received, WritingEnd};

use crate::waiting::{becomes_readable, is_writable_within};

const BYTES_AT_ONCE: usize = 4_096;
const TIME_TO_MAKE_ROOM: Duration = Duration::from_millis(200);

#[test]
fn a_reading_end_never_waits_and_tells_the_end() {
    let (reads, writes) = pipe().unwrap();
    let mut reads = ReadingEnd::over(reads).unwrap();
    let mut writes = WritingEnd::over(writes).unwrap();
    let mut buffer = [0; 2];
    assert_eq!(reads.receive(&mut buffer).unwrap(), Received::NothingYet);
    assert_eq!(writes.send(b"ab").unwrap(), 2);
    assert!(becomes_readable(&reads));
    assert_eq!(reads.receive(&mut buffer).unwrap(), Received::Bytes(2));
    assert_eq!(&buffer, b"ab");
    drop(writes);
    assert!(becomes_readable(&reads));
    assert_eq!(reads.receive(&mut buffer).unwrap(), Received::TheEnd);
}

#[test]
fn a_writing_end_without_room_takes_nothing() {
    let (_reads, writes) = pipe().unwrap();
    let mut writes = WritingEnd::over(writes).unwrap();
    while writes.send(&[0; BYTES_AT_ONCE]).unwrap() > 0
        || is_writable_within(&writes, TIME_TO_MAKE_ROOM)
    {}
    assert_eq!(writes.send(&[0; BYTES_AT_ONCE]).unwrap(), 0);
}
