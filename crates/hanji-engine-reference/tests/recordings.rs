#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use hanji_engine_reference::failure::Failure;
use hanji_engine_reference::recordings::{Program, Screen, recordings_in};

const TOLD: &str = r#"{
  "program": "Claude Code",
  "version": "2.1.0",
  "screen": "alternate",
  "columns": 120,
  "rows": 40,
  "day": "2026-12-22"
}"#;

fn folder_with(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    for (file, text) in files {
        fs::write(folder.join(file), text).unwrap();
    }
    folder
}

#[test]
fn a_recording_is_its_bytes_and_what_the_file_beside_them_tells() {
    let folder = folder_with(
        "a-recording",
        &[
            ("claude-code-alternate-120x40.json", TOLD),
            ("claude-code-alternate-120x40.output", "\x1B[1mhi"),
            ("README.md", "text"),
        ],
    );
    let recordings = recordings_in(&folder).unwrap();
    assert_eq!(recordings.len(), 1);
    assert_eq!(recordings[0].name, "claude-code-alternate-120x40");
    assert_eq!(recordings[0].output, b"\x1B[1mhi");
    assert_eq!(recordings[0].told.program, Program::ClaudeCode);
    assert_eq!(recordings[0].told.screen, Screen::Alternate);
    assert_eq!(recordings[0].told.size().columns, 120);
    assert_eq!(recordings[0].told.size().rows, 40);
}

#[test]
fn a_file_of_another_form_is_refused() {
    let folder = folder_with(
        "another-form",
        &[("zsh.json", r#"{"program": "fish"}"#), ("zsh.output", "")],
    );
    assert!(matches!(
        recordings_in(&folder),
        Err(Failure::RecordingNotUnderstood { .. })
    ));
}

#[test]
fn a_recording_without_its_bytes_is_refused() {
    let folder = folder_with("without-bytes", &[("vim.json", TOLD)]);
    assert!(matches!(
        recordings_in(&folder),
        Err(Failure::FileNotRead { .. })
    ));
}
