#![cfg(test)]

#[path = "../../hanji-engine/tests/terminal/readings.rs"]
mod readings;

use hanji_engine::terminal::Terminal;
use hanji_engine_reference::engine_side::screen_of;
use hanji_engine_reference::recordings::{folder_of_the_recordings, recordings_in};
use readings::{Reading, reading_of};

fn reading_whatever_the_calls(terminal: &Terminal) -> Reading {
    Reading {
        numbers_of_the_calls: String::new(),
        ..reading_of(terminal)
    }
}

#[test]
fn each_recording_gives_the_same_at_once_and_one_byte_at_a_time() {
    let recordings = recordings_in(&folder_of_the_recordings()).unwrap();
    assert!(
        !recordings.is_empty(),
        "recordings/README.md says how to make a recording"
    );
    for recording in recordings {
        let name = &recording.name;
        let mut at_once = Terminal::new(recording.told.size()).unwrap();
        let mut byte_by_byte = Terminal::new(recording.told.size()).unwrap();
        at_once.take(&recording.output);
        for byte in &recording.output {
            byte_by_byte.take(&[*byte]);
        }
        assert!(
            reading_whatever_the_calls(&at_once) == reading_whatever_the_calls(&byte_by_byte),
            "{name}"
        );
        assert!(
            at_once.take_the_replies() == byte_by_byte.take_the_replies(),
            "{name}"
        );
        assert_eq!(
            at_once.take_the_copied_text(),
            byte_by_byte.take_the_copied_text(),
            "{name}"
        );
        assert_eq!(
            at_once.take_the_bell(),
            byte_by_byte.take_the_bell(),
            "{name}"
        );
        assert_eq!(
            screen_of(&mut at_once),
            screen_of(&mut byte_by_byte),
            "{name}"
        );
    }
}
