#![cfg(test)]

use hanji_engine::terminal::Terminal;

use crate::reading::{after, rows_in};
use crate::readings::Reading;
use crate::settings::{reading_whatever_the_calls, settings_of};

const MODES_AND_TEXT: &str = "\x1B[2;10r\x1B[?1000;1006;2004h\x1B[4h\x1B[>1u\x1B[1;31mab";

fn reading_and_settings_of(terminal: &mut Terminal) -> (Reading, String) {
    (reading_whatever_the_calls(terminal), settings_of(terminal))
}

fn assert_that_nothing_changes(before: &str, sequence: &str) {
    let mut terminal = after((80, 24), before);
    let as_before = reading_and_settings_of(&mut terminal);
    terminal.take(sequence.as_bytes());
    assert!(terminal.take_the_replies().is_empty(), "{sequence:?}");
    assert!(!terminal.take_the_bell(), "{sequence:?}");
    assert_eq!(
        reading_and_settings_of(&mut terminal),
        as_before,
        "{sequence:?}"
    );
}

#[test]
fn a_string_of_another_terminal_changes_nothing() {
    for string in [
        "\x1B]9;4;0;\x1B\\",
        "\x1B]1337;x=y\x07",
        "\x1B_Ga=T,f=24,s=1,v=1;AAAA\x1B\\",
        "\x1B^a message\x1B\\",
        "\x1BXa string\x1B\\",
        "\x1BPq#0;2;0;0;0#0~~@@vv\x1B\\",
    ] {
        assert_that_nothing_changes(MODES_AND_TEXT, string);
    }
}

#[test]
fn a_sequence_without_a_meaning_changes_nothing_and_text_goes_on_behind_it() {
    let sequences = ["\x1B[5z", "\x1BZ", "\x1B#8", "\x1B[?9999h"];
    for sequence in sequences {
        assert_that_nothing_changes("ab", sequence);
    }
    let terminal = after((80, 24), &format!("ab{}x", sequences.concat()));
    assert_eq!(rows_in(&terminal, 1, 1), ["abx"]);
    assert_eq!(rows_in(&terminal, 2, 24), vec![""; 23]);
}

#[test]
fn a_control_without_a_meaning_shows_nothing_and_gets_no_reply() {
    let controls: String = ('\x01'..='\x06')
        .chain('\x10'..='\x17')
        .chain(['\x19'])
        .chain('\x1C'..='\x1F')
        .collect();
    let mut terminal = after((80, 24), &format!("a{controls}b"));
    assert_eq!(rows_in(&terminal, 1, 1), ["ab"]);
    assert_eq!(rows_in(&terminal, 2, 24), vec![""; 23]);
    assert_eq!(terminal.take_the_replies(), b"");
}
