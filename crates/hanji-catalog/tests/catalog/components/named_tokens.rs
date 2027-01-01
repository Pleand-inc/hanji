#![cfg(test)]

use hanji_catalog::catalogue::Catalogue;
use hanji_catalog::components::named_tokens::faults_of;
use hanji_catalog::tokens::probe::Probe;

use crate::json::Json;
use crate::world::{catalogue_after, committed, shipped};

const TOKENS_OF_THE_BUTTON: [&str; 10] = [
    "T-size-button",
    "T-size-control",
    "T-spacing-control",
    "T-radius-control",
    "T-text-small",
    "T-color-text-primary",
    "T-color-border-edge",
    "T-color-background-hover",
    "T-color-background-shown",
    "T-color-background-panel",
];
const TOKENS_OF_THE_FRAME_ALONE: [&str; 3] =
    ["T-size-list", "T-size-drawer", "T-color-border-edge"];
const HOLDERS_OF_THE_GROUPS: &[&str] = &["C-9"];
const HOLDERS_OF_THE_ROUND_CORNERS_OF_A_GROUP: &[&str] =
    &["C-9", "C-12", "C-13", "C-14", "C-17", "C-18", "C-20"];
const HOLDERS_OF_THE_RAISED_SURFACE: &[&str] = &[
    "C-7", "C-8", "C-9", "C-12", "C-14", "C-15", "C-16", "C-17", "C-19", "C-20",
];
const HOLDERS_OF_A_WIDE_CHOICE: &[&str] = &["C-7", "C-8", "C-9"];
const HOLDERS_OF_A_STEP: &[&str] = &["C-7", "C-8", "C-9", "C-16"];
const HOLDERS_OF_A_TRACK: &[&str] = &["C-7", "C-8", "C-9", "C-15", "C-16"];
const HOLDERS_OF_THE_ROWS_OF_THE_SETTINGS: &[&str] = &["C-8", "C-9", "C-17"];
const HOLDERS_OF_THE_SAMPLE: &[&str] = &["C-9", "C-18"];

fn tokens_of(catalogue: &Catalogue, number: &str) -> Vec<String> {
    let pieces = catalogue.patterns.iter().chain(&catalogue.components);
    let mut pieces = pieces.filter(|piece| piece.head.has_the_number(number));
    pieces.next().unwrap().tokens().to_vec()
}

fn with_the_token(path: &str, token: &str) -> Catalogue {
    catalogue_after(|catalogue| {
        let tokens = catalogue.at(&format!("{path}/structure/tokens")).items();
        tokens.push(Json::Text(token.to_owned()));
    })
}

fn without_the_token(path: &str, token: &str) -> Catalogue {
    catalogue_after(|catalogue| {
        let tokens = catalogue.at(&format!("{path}/structure/tokens")).items();
        tokens.retain(|held| *held != Json::Text(token.to_owned()));
    })
}

#[test]
fn the_entries_name_the_tokens_that_change_their_examples() {
    let probe = Probe::of(&shipped()).unwrap();
    let faults = |catalogue: &Catalogue| -> Vec<String> {
        let faults = faults_of(catalogue, &probe).into_iter();
        faults.map(|fault| fault.to_string()).collect()
    };

    assert_eq!(faults(&committed()), Vec::<String>::new());
    assert_eq!(
        faults(&with_the_token("components/C-3", "T-size-row")),
        ["C-3 (Button): it names T-size-row, which changes none of its examples"]
    );
    assert_eq!(
        faults(&without_the_token("components/C-3", "T-radius-control")),
        ["C-3 (Button): it does not name T-radius-control, which changes one of its examples"]
    );
    assert_eq!(
        faults(&without_the_token("patterns/P-1", "T-size-list")),
        ["P-1 (Window frame): it does not name T-size-list, which changes one of its examples"]
    );
}

#[test]
fn the_button_and_the_frame_name_their_tokens() {
    let catalogue = committed();

    let of_the_frame = tokens_of(&catalogue, "P-1");
    let of_the_list = tokens_of(&catalogue, "C-4");

    assert_eq!(tokens_of(&catalogue, "C-3"), TOKENS_OF_THE_BUTTON);
    let mut wanted: Vec<&str> = TOKENS_OF_THE_FRAME_ALONE.into();
    wanted.extend(of_the_list.iter().map(String::as_str));
    wanted.sort_unstable();
    let mut held: Vec<&str> = of_the_frame.iter().map(String::as_str).collect();
    held.sort_unstable();
    assert_eq!(held, wanted);
    assert!(!held.contains(&"T-spacing-bar"));
}

fn entries_that_name(token: &str) -> Vec<&'static str> {
    let catalogue = committed();
    let numbers = [
        "P-1", "C-1", "C-2", "C-3", "C-4", "C-5", "C-6", "C-7", "C-8", "C-9", "C-10", "C-11",
        "C-12", "C-13", "C-14", "C-15", "C-16", "C-17", "C-18", "C-19", "C-20",
    ];
    let numbers = numbers.into_iter();
    numbers
        .filter(|number| {
            let tokens = tokens_of(&catalogue, number);
            tokens.iter().any(|held| held == token)
        })
        .collect()
}

#[test]
fn the_sizes_of_the_command_palette_are_named_by_the_palette_and_by_its_row() {
    for (token, holders) in [
        ("T-size-command-palette", &["C-20"][..]),
        ("T-size-command-field", &["C-20"]),
        ("T-size-command", &["C-19", "C-20"]),
    ] {
        assert_eq!(entries_that_name(token), holders, "{token}");
    }
}

#[test]
fn the_space_between_the_lines_is_named_by_the_row_and_by_what_holds_it() {
    assert_eq!(
        entries_that_name("T-spacing-lines"),
        ["P-1", "C-1", "C-4", "C-8", "C-9", "C-12", "C-14", "C-17"]
    );
}

#[test]
fn the_tokens_of_the_groups_and_of_the_choices_are_named_by_what_holds_them_alone() {
    for (token, wanted) in [
        ("T-spacing-groups", HOLDERS_OF_THE_GROUPS),
        ("T-radius-group", HOLDERS_OF_THE_ROUND_CORNERS_OF_A_GROUP),
        ("T-size-choice", HOLDERS_OF_THE_GROUPS),
        ("T-size-wide-choice", HOLDERS_OF_A_WIDE_CHOICE),
        ("T-size-setting", HOLDERS_OF_THE_ROWS_OF_THE_SETTINGS),
        ("T-size-sample", HOLDERS_OF_THE_SAMPLE),
        ("T-spacing-sample", HOLDERS_OF_THE_SAMPLE),
        ("T-spacing-track", HOLDERS_OF_A_TRACK),
        ("T-radius-choice", HOLDERS_OF_A_STEP),
        ("T-color-background-track", HOLDERS_OF_A_STEP),
        ("T-color-background-raised", HOLDERS_OF_THE_RAISED_SURFACE),
    ] {
        assert_eq!(entries_that_name(token), wanted, "{token}");
    }
    assert!(!entries_that_name("T-size-button").contains(&"C-7"));
    assert!(!entries_that_name("T-spacing-rows").contains(&"C-9"));
}
