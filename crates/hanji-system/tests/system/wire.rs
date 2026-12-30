#![cfg(test)]

use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::time::Duration;

use hanji_system::Wire;

use crate::waiting::{becomes_readable, is_readable_within, is_writable_within};

const LONGEST_WAIT: Duration = Duration::from_secs(20);
const LONG_ENOUGH_FOR_A_BYTE: Duration = Duration::from_millis(200);
const LONG_ENOUGH_FOR_A_SYSTEM_THAT_MAKES_ROOM_BIT_BY_BIT: Duration = Duration::from_secs(3);

fn wire_and_its_other_end() -> (Wire, TcpStream) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let wire = Wire::over(TcpStream::connect(listener.local_addr().unwrap()).unwrap());
    let (other_end, _address) = listener.accept().unwrap();
    other_end.set_read_timeout(Some(LONGEST_WAIT)).unwrap();
    (wire, other_end)
}

fn wire_that_waits_no_more() -> (Wire, TcpStream) {
    let (mut wire, other_end) = wire_and_its_other_end();
    wire.waits_no_more().unwrap();
    (wire, other_end)
}

fn fill(wire: &mut Wire) -> usize {
    let mut sent = 0;
    while is_writable_within(wire, LONG_ENOUGH_FOR_A_SYSTEM_THAT_MAKES_ROOM_BIT_BY_BIT) {
        match wire.write(&[7; 16_384]) {
            Ok(count) => sent += count,
            Err(cause) => assert_eq!(cause.kind(), ErrorKind::WouldBlock),
        }
    }
    sent
}

#[test]
fn a_wire_gives_up_a_read_after_the_longest_wait() {
    let (mut wire, _other_end) = wire_and_its_other_end();
    wire.limit_each_wait(LONG_ENOUGH_FOR_A_BYTE).unwrap();
    let cause = wire.read(&mut [0]).unwrap_err();
    assert!([ErrorKind::TimedOut, ErrorKind::WouldBlock].contains(&cause.kind()));
}

#[test]
fn a_wire_that_waits_no_more_is_ready_for_what_came_and_for_the_end() {
    let (mut wire, mut other_end) = wire_that_waits_no_more();
    let mut bytes = [0; 5];
    assert!(!is_readable_within(&wire, LONG_ENOUGH_FOR_A_BYTE));
    assert_eq!(
        wire.read(&mut bytes).unwrap_err().kind(),
        ErrorKind::WouldBlock
    );
    other_end.write_all(b"hanji").unwrap();
    assert!(becomes_readable(&wire));
    assert_eq!(wire.read(&mut bytes).unwrap(), 5);
    assert_eq!(&bytes, b"hanji");
    drop(other_end);
    assert!(becomes_readable(&wire));
    assert_eq!(wire.read(&mut bytes).unwrap(), 0);
}

#[test]
fn what_was_sent_before_a_wire_is_let_go_arrives_before_the_end() {
    let (mut wire, mut other_end) = wire_that_waits_no_more();
    assert_eq!(wire.write(b"farewell").unwrap(), 8);
    drop(wire);
    let mut came = Vec::new();
    other_end.read_to_end(&mut came).unwrap();
    assert_eq!(came, b"farewell");
}

#[cfg(windows)]
#[test]
fn an_end_that_takes_nothing_holds_a_wire_that_was_let_go_for_five_seconds() {
    let (mut wire, mut other_end) = wire_that_waits_no_more();
    let sent = fill(&mut wire);
    drop(wire);
    std::thread::sleep(Duration::from_secs(7));
    let mut came = Vec::new();
    other_end.read_to_end(&mut came).unwrap_or_default();
    assert!(came.len() < sent, "{} of {sent} came", came.len());
}

#[test]
fn a_wire_takes_no_more_while_its_other_end_takes_nothing_and_goes_on_after_it() {
    let (mut wire, mut other_end) = wire_that_waits_no_more();
    let sent = fill(&mut wire);
    assert!(!is_writable_within(&wire, LONG_ENOUGH_FOR_A_BYTE));
    let mut came = vec![0; sent];
    other_end.read_exact(&mut came).unwrap();
    assert!(is_writable_within(&wire, LONGEST_WAIT));
}
