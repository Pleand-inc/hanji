#![cfg(test)]

use hanji_catalog::lists::ListName;

use crate::json::Json;
use crate::world::{
    committed, default_configuration, faults_after, faults_with, faults_with_the_default,
    shipped_with,
};

const LAST_SIZE: &str = ":radius-group 10";
const BACKGROUNDS_OF_THE_NAMES: [&str; 7] = [
    "color-background-panel",
    "color-background-raised",
    "color-background-shown",
    "color-background-hover",
    "color-background-page",
    "color-background-track",
    "color-background-thumb",
];
const BACKGROUNDS_OF_THE_QUIET_TEXTS: [&str; 5] = [
    "color-background-panel",
    "color-background-raised",
    "color-background-shown",
    "color-background-hover",
    "color-background-page",
];
const BACKGROUNDS_OF_THE_MAIN_BUTTON: [&str; 3] = [
    "color-background-accent",
    "color-background-accent-hover",
    "color-background-accent-pressed",
];
const BACKGROUNDS_OF_THE_ERRORS: [&str; 4] = [
    "color-background-panel",
    "color-background-raised",
    "color-background-shown",
    "color-background-hover",
];
const BACKGROUNDS_OF_THE_MARKS: [&str; 3] = [
    "color-background-panel",
    "color-background-shown",
    "color-background-hover",
];

fn backgrounds_of(text: &str) -> &'static [&'static str] {
    match text {
        "color-text-primary" => &BACKGROUNDS_OF_THE_NAMES,
        "color-text-quiet" => &BACKGROUNDS_OF_THE_QUIET_TEXTS,
        "color-text-on-accent" => &BACKGROUNDS_OF_THE_MAIN_BUTTON,
        "color-text-error" => &BACKGROUNDS_OF_THE_ERRORS,
        _ => &BACKGROUNDS_OF_THE_MARKS,
    }
}

#[test]
fn the_committed_tokens_are_those_of_the_file_with_their_uses() {
    let mut declared = default_configuration().tokens;
    let catalogue = committed();
    let mut listed = Vec::new();
    let mut count_of_texts = 0;

    for token in &catalogue.tokens {
        let name = token.name.value().unwrap();
        let usage = token.usage.value().unwrap();
        assert!(usage.contains(char::is_alphabetic), "{name}");
        if name.starts_with("color-text-") {
            assert_eq!(token.stands_on.items(), backgrounds_of(name), "{name}");
            count_of_texts += 1;
        }
        listed.push(name.clone());
    }

    declared.sort();
    listed.sort();
    assert_eq!(listed, declared);
    assert_eq!((listed.len(), count_of_texts), (66, 6));
    let entries = catalogue.entries().all.into_iter();
    let tokens = entries.filter(|read| read.entry.list == ListName::Tokens);
    assert_eq!(tokens.count(), 66);
}

#[test]
fn a_token_on_one_side_alone_is_named() {
    let with_an_edge = format!("{LAST_SIZE}\n   :size-edge 6");
    let shipped = shipped_with(("tokens.scm", LAST_SIZE), &with_an_edge);
    let entry = r#"{ "name": "size-edge", "use": "The size of an edge." }"#;
    let listed = faults_after(|catalogue| {
        catalogue.at("tokens").items().push(Json::read(entry));
    });

    assert_eq!(
        faults_with_the_default(&shipped),
        ["no entry is that of the token `size-edge`"]
    );
    assert_eq!(
        listed,
        ["T-size-edge (size-edge): `tokens.scm` holds no such token"]
    );
}

#[test]
fn a_number_in_the_use_of_a_token_is_named_with_the_token() {
    for number in ["C-12", "C-1"] {
        let usage = format!("\"The height of {number}.\"");
        let faults = faults_with("tokens/size-row/use", &usage);

        assert_eq!(
            faults,
            [format!("T-size-row (size-row): `use` speaks of {number}")]
        );
    }
}

#[test]
fn a_token_without_a_use_or_with_a_misplaced_background_is_named() {
    for usage in [r#""""#, r#""—""#, r#""12""#] {
        assert_eq!(
            faults_with("tokens/size-row/use", usage),
            ["T-size-row (size-row): `use` says nothing"],
            "{usage}"
        );
    }
    let misplaced = faults_with("tokens/size-row/standsOn", r#"["color-background-panel"]"#);
    let missing = faults_after(|catalogue| catalogue.take_out("tokens/color-text-quiet/standsOn"));

    assert_eq!(
        misplaced,
        ["T-size-row (size-row): it holds no key `standsOn`"]
    );
    assert_eq!(
        missing,
        ["T-color-text-quiet (color-text-quiet): the key `standsOn` is missing"]
    );
}
