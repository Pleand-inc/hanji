#![cfg(test)]

use hanji_engine::terminal::{Kind, Place, Terminal};

use crate::reading::{cursor_of, terminal_of};
use crate::settings::{reading_whatever_the_calls, settings_of};
use crate::states::RECORDING;

const MOST_BYTES_OF_THE_REPLIES: usize = 65_536;
const REPLY: &[u8] = b"\x1B[?62;22;52c";

fn after_calls(calls: &[&[u8]]) -> Terminal {
    let mut terminal = terminal_of(20, 6);
    for bytes in calls {
        terminal.take(bytes);
    }
    terminal
}

#[test]
fn a_recording_gives_the_same_at_once_and_one_byte_at_a_time() {
    let recording = RECORDING.concat().into_bytes();
    let mut at_once = after_calls(&[&recording]);
    let mut byte_by_byte = after_calls(&recording.chunks(1).collect::<Vec<_>>());
    assert_eq!(
        reading_whatever_the_calls(&at_once),
        reading_whatever_the_calls(&byte_by_byte)
    );
    let replies = at_once.take_the_replies();
    assert_ne!(replies, b"");
    assert_eq!(replies, byte_by_byte.take_the_replies());
    assert_eq!(at_once.take_the_copied_text(), Some("한".to_owned()));
    assert_eq!(byte_by_byte.take_the_copied_text(), Some("한".to_owned()));
    assert!(at_once.take_the_bell() && byte_by_byte.take_the_bell());
    assert_eq!(settings_of(&mut at_once), settings_of(&mut byte_by_byte));
}

#[test]
fn a_character_that_is_cut_between_two_calls_is_one_of_two_cells() {
    for (calls, character) in [
        ([&b"\xED\x95"[..], b"\x9C"], "한"),
        (
            ["\u{1F9D1}".as_bytes(), "\u{200D}\u{1F33E}".as_bytes()],
            "\u{1F9D1}\u{200D}\u{1F33E}",
        ),
    ] {
        let terminal = after_calls(&calls);
        let cell = |column| terminal.cell(Place { row: 0, column }).unwrap();
        assert_eq!(cell(0).kind, Kind::FirstOfTwo, "{character}");
        assert_eq!(
            cell(0).points.as_slice().iter().collect::<String>(),
            character
        );
        assert_eq!(cell(1).kind, Kind::SecondOfTwo, "{character}");
        assert_eq!(cell(2).kind, Kind::Empty, "{character}");
        assert_eq!(cursor_of(&terminal), (1, 3), "{character}");
    }
}

#[test]
fn each_read_of_the_caller_makes_room_for_as_many_replies_and_leaves_the_screen() {
    let queries = b"\x1B[c".repeat(100_000);
    let most_whole_replies = REPLY.repeat(MOST_BYTES_OF_THE_REPLIES / REPLY.len());
    let mut in_one_call = after_calls(&[&queries]);
    assert!(in_one_call.take_the_replies() == most_whole_replies);
    let mut in_two_calls = after_calls(&[]);
    for half in queries.chunks(queries.len() / 2) {
        in_two_calls.take(half);
        assert!(in_two_calls.take_the_replies() == most_whole_replies);
    }
    assert_eq!(
        reading_whatever_the_calls(&in_one_call),
        reading_whatever_the_calls(&in_two_calls)
    );
}
