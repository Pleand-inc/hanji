#![cfg(test)]

use std::path::Path;

use hanji_window::missing_app::{MissingApp, app_beside};
use hanji_window::version::is_the_app_of_this_build;

const SOURCE_OF_THE_WINDOW_PROGRAM_OF_MACOS: &str =
    include_str!("../../../../swift/hanji/Sources/MissingApp.swift");

#[test]
fn the_words_are_those_of_the_window_program_of_macos() {
    for missing in [MissingApp::HasNoFile, MissingApp::IsOfAnotherBuild] {
        let written = missing.reason().unwrap().replace('\n', "\\n");
        assert!(
            SOURCE_OF_THE_WINDOW_PROGRAM_OF_MACOS.contains(&format!("\"{written}\"")),
            "{written}"
        );
    }
}

#[test]
fn an_app_that_was_not_started_yet_has_no_reason_to_show() {
    assert_eq!(MissingApp::WasNotStartedYet.reason(), None);
}

#[test]
fn the_app_is_looked_for_beside_the_program_alone() {
    assert_eq!(
        app_beside(Path::new("programs/hanji.exe")),
        Path::new("programs/hanji-app.exe")
    );
}

#[test]
fn the_app_is_of_this_build_when_its_version_and_its_commit_are_those_of_hanji() {
    let version = env!("CARGO_PKG_VERSION");
    let commit = option_env!("HANJI_COMMIT").unwrap_or("unbuilt");
    let own = format!("hanji-app {version} {commit}");
    for end in ["\n", "\r\n"] {
        assert!(is_the_app_of_this_build(format!("{own}{end}").as_bytes()));
    }
    for other in [
        String::new(),
        format!("hanji-app {version} another"),
        format!("hanji-app 0.0.1 {commit}"),
        format!("hanji {version} {commit}"),
    ] {
        assert!(!is_the_app_of_this_build(other.as_bytes()), "{other}");
    }
}
