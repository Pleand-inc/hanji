#![cfg(test)]

use hanji_engine::terminal::{Size, Terminal};
use hanji_engine_reference::comparison::{BYTES_OF_A_PART, compare};
use hanji_engine_reference::pieces::Stream;
use hanji_engine_reference::recordings::{
    Program, Screen, folder_of_the_recordings, recordings_in,
};
use hanji_engine_reference::reference_side::Reference;
use hanji_engine_reference::report::Outcome;

const RECORDINGS_THAT_THE_SPEC_NAMES: [(Program, Screen); 5] = [
    (Program::ClaudeCode, Screen::Main),
    (Program::ClaudeCode, Screen::Alternate),
    (Program::CodexCli, Screen::Main),
    (Program::Zsh, Screen::Main),
    (Program::Vim, Screen::Alternate),
];

const SIZE: Size = Size {
    columns: 80,
    rows: 24,
};

#[test]
fn there_is_a_recording_of_each_program_that_the_spec_names() {
    let recordings = recordings_in(&folder_of_the_recordings()).unwrap();
    let missing = RECORDINGS_THAT_THE_SPEC_NAMES
        .into_iter()
        .filter(|(program, screen)| {
            !recordings.iter().any(|recording| {
                recording.told.program == *program && recording.told.screen == *screen
            })
        })
        .collect::<Vec<_>>();
    assert!(
        missing.is_empty(),
        "recordings/README.md says how to make these: {missing:?}"
    );
}

#[test]
fn each_recording_gives_the_screen_of_the_reference() {
    for recording in recordings_in(&folder_of_the_recordings()).unwrap() {
        let stream = Stream::of_output(recording.told.size(), &recording.output);
        let report = compare(&stream, BYTES_OF_A_PART).unwrap();
        println!("{}: {report}", recording.name);
        assert_eq!(report.outcome, Outcome::Same, "{}", recording.name);
    }
}

#[test]
fn histories_that_differ_are_no_fault_and_the_report_says_that_they_were_not_compared() {
    let output = b"x\r\n".repeat(10_200);
    let mut engine = Terminal::new(SIZE).unwrap();
    engine.take(&output);
    let mut reference = Reference::new(SIZE).unwrap();
    reference.take(&output);
    assert_ne!(
        engine.count_of_rows_of_the_history(),
        reference.count_of_rows_of_the_history().unwrap()
    );
    let report = compare(&Stream::of_output(SIZE, &output), BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same);
    assert_eq!(report.places, output.len().div_ceil(BYTES_OF_A_PART));
    assert!(
        report
            .to_string()
            .ends_with("the histories were not compared\n")
    );
}
