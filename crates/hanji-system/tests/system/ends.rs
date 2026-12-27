use std::io::pipe;

use hanji_system::{ReadingEnd, Received, WritingEnd};

use crate::waiting::becomes_readable;

const BYTES_AT_ONCE: usize = 4_096;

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
    assert_eq!(reads.receive(&mut buffer).unwrap(), Received::TheEnd);
}

#[test]
fn a_writing_end_without_room_takes_nothing() {
    let (_reads, writes) = pipe().unwrap();
    let mut writes = WritingEnd::over(writes).unwrap();
    while writes.send(&[0; BYTES_AT_ONCE]).unwrap() > 0 {}
    assert_eq!(writes.send(&[0; BYTES_AT_ONCE]).unwrap(), 0);
}
