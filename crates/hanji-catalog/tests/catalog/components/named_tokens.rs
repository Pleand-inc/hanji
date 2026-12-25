#![cfg(test)]

use hanji_catalog::catalogue::Catalogue;
use hanji_catalog::components::named_tokens::faults_of;
use hanji_catalog::tokens::probe::Probe;

use crate::json::Json;
use crate::world::{catalogue_after, committed, shipped};

const TOKENS_OF_THE_BUTTON: [&str; 8] = [
    "T-size-button",
    "T-size-control",
    "T-spacing-control",
    "T-radius-control",
    "T-text-small",
    "T-color-text-primary",
    "T-color-background-hover",
    "T-color-background-panel",
];
const TOKENS_OF_THE_FRAME_ITSELF: [&str; 3] =
    ["T-size-list", "T-size-drawer", "T-color-border-edge"];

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
    let mut wanted: Vec<&str> = TOKENS_OF_THE_FRAME_ITSELF.into();
    wanted.extend(of_the_list.iter().map(String::as_str));
    wanted.sort_unstable();
    let mut held: Vec<&str> = of_the_frame.iter().map(String::as_str).collect();
    held.sort_unstable();
    assert_eq!(held, wanted);
    assert!(!held.contains(&"T-spacing-bar"));
}

#[test]
fn the_space_between_the_lines_is_named_by_the_row_and_by_what_holds_it() {
    let catalogue = committed();

    for (number, names_it) in [
        ("P-1", true),
        ("C-1", true),
        ("C-2", false),
        ("C-3", false),
        ("C-4", true),
        ("C-5", false),
        ("C-6", false),
        ("C-7", false),
        ("C-8", true),
        ("C-9", true),
    ] {
        let tokens = tokens_of(&catalogue, number);
        let is_named = tokens.iter().any(|token| token == "T-spacing-lines");
        assert_eq!(is_named, names_it, "{number}");
    }
}
