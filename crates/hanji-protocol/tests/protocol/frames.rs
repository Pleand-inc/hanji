#![cfg(test)]

use hanji_protocol::closing::Reason;
use hanji_protocol::fault::{Fault, NotWritten};
use hanji_protocol::frame::{MOST_BYTES_OF_A_MESSAGE, message_at_the_start};
use hanji_protocol::purpose::Purpose;
use hanji_protocol::viewer::FromViewer;

use crate::samples::{input, message, without_its_length};

const BYTES_BESIDE_THE_TEXT_OF_THE_LARGEST_INPUT: usize = 7;

#[test]
fn a_message_that_arrives_a_byte_at_a_time_is_read_once_it_is_whole() {
    let bytes = input(b"ls\r").to_bytes().unwrap();
    for end in 0..bytes.len() {
        assert_eq!(message_at_the_start(&bytes[..end]), Ok(None), "{end} bytes");
    }
    assert_eq!(
        message_at_the_start(&bytes),
        Ok(Some((&bytes[4..], [].as_slice())))
    );
}

#[test]
fn messages_that_arrive_in_one_piece_are_read_in_their_order() {
    let sent = [input(b"a"), input(b"bc"), input(b"d")];
    let mut buffer = Vec::new();
    for message in &sent {
        buffer.extend(message.to_bytes().unwrap());
    }
    buffer.extend([9, 0]);
    let mut got = Vec::new();
    let mut rest = buffer.as_slice();
    while let Some((message, after)) = message_at_the_start(rest).unwrap() {
        got.push(FromViewer::read(message, Purpose::Attach).unwrap());
        rest = after;
    }
    assert_eq!(got, sent);
    assert_eq!(rest, [9, 0]);
}

#[test]
fn a_message_is_its_length_its_kind_and_its_body() {
    let bytes = message(5, &[0, 1]);
    assert_eq!(bytes, [3, 0, 0, 0, 5, 0, 1]);
    assert_eq!(
        FromViewer::read(without_its_length(&bytes), Purpose::Attach)
            .unwrap()
            .to_bytes(),
        Ok(bytes)
    );
}

#[test]
fn an_input_may_have_the_largest_length_and_no_more() {
    let most = MOST_BYTES_OF_A_MESSAGE - BYTES_BESIDE_THE_TEXT_OF_THE_LARGEST_INPUT;
    let largest = input(&vec![b'x'; most]);
    let bytes = largest.to_bytes().unwrap();
    assert_eq!(bytes[..4], 1_048_576_u32.to_le_bytes());
    assert_eq!(
        FromViewer::read(without_its_length(&bytes), Purpose::Attach),
        Ok(largest)
    );
    assert_eq!(
        input(&vec![b'x'; most + 1]).to_bytes(),
        Err(NotWritten::TooLong(1_048_577))
    );
}

#[test]
fn a_message_of_the_length_1_is_a_kind_without_a_body() {
    let bytes = [1, 0, 0, 0, 5];
    assert_eq!(without_its_length(&bytes), [5]);
    let fault = FromViewer::read(&[5], Purpose::Attach).unwrap_err();
    assert_eq!(fault.reason(), Reason::MessageMalformed);
}

#[test]
fn a_length_outside_the_limits_is_a_fault_before_the_body_arrives() {
    for length in [0, 1_048_577, u32::MAX] {
        let fault = message_at_the_start(&length.to_le_bytes()).unwrap_err();
        assert_eq!(fault, Fault::Size(length));
        assert_eq!(fault.reason(), Reason::MessageSize);
    }
}
