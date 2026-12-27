use std::io::{Read, Write};
use std::process::Stdio;

use hanji_system::{ReadingEnd, Received};

use super::other_programs::program;
use crate::waiting::becomes_readable;

#[test]
fn a_program_reads_and_writes_at_its_standard_ends() {
    let mut other = program("sends_back_what_it_gets")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = other.stdin.take().unwrap();
    let mut says = ReadingEnd::of_a_program(other.stdout.take().unwrap()).unwrap();
    input.write_all(b"<there-and-back>").unwrap();
    drop(input);
    let mut said = Vec::new();
    let mut buffer = [0; 64];
    loop {
        assert!(becomes_readable(&says));
        match says.receive(&mut buffer).unwrap() {
            Received::Bytes(count) => said.extend_from_slice(&buffer[..count]),
            Received::NothingYet => {}
            Received::TheEnd => break,
        }
    }
    assert!(other.wait().unwrap().success());
    assert!(String::from_utf8_lossy(&said).contains("<there-and-back>"));
}

#[test]
fn the_end_of_the_standard_input_is_told() {
    let mut other = program("ends_with_its_input")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = other.stdin.take().unwrap();
    input.write_all(b"not the end").unwrap();
    drop(input);
    let mut said = String::new();
    other
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut said)
        .unwrap();
    assert!(other.wait().unwrap().success());
    assert!(said.contains("ended-after-"), "{said:?}");
}
