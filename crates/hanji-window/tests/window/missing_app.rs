#![cfg(test)]

use std::path::Path;

use hanji_window::missing_app::{REASON_OF_A_MISSING_APP, app_beside};

const SOURCE_OF_THE_WINDOW_PROGRAM_OF_MACOS: &str =
    include_str!("../../../../swift/hanji/Sources/MissingApp.swift");

#[test]
fn the_words_are_those_of_the_window_program_of_macos() {
    let written = REASON_OF_A_MISSING_APP.replace('\n', "\\n");
    assert!(SOURCE_OF_THE_WINDOW_PROGRAM_OF_MACOS.contains(&format!("\"{written}\"")));
}

#[test]
fn the_app_is_looked_for_beside_the_program_alone() {
    assert_eq!(
        app_beside(Path::new("programs/hanji.exe")),
        Path::new("programs/hanji-app.exe")
    );
}
