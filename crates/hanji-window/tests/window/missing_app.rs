#![cfg(test)]

use std::path::Path;

use hanji_configuration::pipe::shape::{Area, Size};
use hanji_window::both_windows::WindowOfHanji;
use hanji_window::missing_app::{MissingApp, PlacesOfTheReason, TITLE_OF_THE_BUTTON, app_beside};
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
fn the_button_of_the_quick_terminal_has_the_title_of_macos() {
    assert!(SOURCE_OF_THE_WINDOW_PROGRAM_OF_MACOS.contains(&format!("\"{TITLE_OF_THE_BUTTON}\"")));
}

#[test]
fn the_quick_terminal_has_a_button_below_the_words_and_the_main_window_has_none() {
    let room = Size {
        width: 1600.0,
        height: 400.0,
    };
    let places = PlacesOfTheReason::in_the_window(WindowOfHanji::QuickTerminal, room);
    let button = places.button.unwrap();
    assert!(places.text.y + places.text.height < button.y);
    let above = places.text.y;
    let below = room.height - button.y - button.height;
    assert_eq!(above.to_bits(), below.to_bits());
    let left = button.x;
    let right = room.width - button.x - button.width;
    assert_eq!(left.to_bits(), right.to_bits());

    let of_the_main_window = PlacesOfTheReason::in_the_window(WindowOfHanji::Main, room);
    assert_eq!(of_the_main_window.text, Area::at_the_origin(room));
    assert_eq!(of_the_main_window.button, None);
}

#[test]
fn the_button_is_in_view_in_a_quick_terminal_of_five_rows() {
    let of_five_rows = Size {
        width: 1600.0,
        height: 85.0,
    };
    let places = PlacesOfTheReason::in_the_window(WindowOfHanji::QuickTerminal, of_five_rows);
    let button = places.button.unwrap();
    assert!(places.text.y >= 0.0);
    assert!(button.y + button.height <= of_five_rows.height);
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
