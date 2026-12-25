#![cfg(test)]

use hanji_catalog::tokens::names::faults_of;
use hanji_catalog::tokens::written::{TableName, WrittenTokens};

use crate::world::{shipped, shipped_with};

const LAST_LIGHT_COLOR: &str = ":color-border-edge \"#cfcfd6\"";
const LAST_SIZE: &str = ":radius-control 6";

fn faults_with_a_color(name: &str) -> Vec<String> {
    let after = format!("{LAST_LIGHT_COLOR}\n   :{name} \"#ffffff\"");
    faults_with(LAST_LIGHT_COLOR, &after)
}

fn faults_with_a_size(name: &str) -> Vec<String> {
    faults_with(LAST_SIZE, &format!("{LAST_SIZE}\n   :{name} 6"))
}

fn faults_with(before: &str, after: &str) -> Vec<String> {
    let shipped = shipped_with(("tokens.scm", before), after);
    let faults = faults_of(&WrittenTokens::of(&shipped).unwrap()).into_iter();
    faults.map(|fault| fault.to_string()).collect()
}

fn fault_of(name: &str) -> String {
    format!("`{name}` is no name of a token of its table")
}

#[test]
fn each_committed_name_starts_with_the_words_of_a_kind_of_its_table() {
    let written = WrittenTokens::of(&shipped()).unwrap();

    assert_eq!(faults_of(&written), []);
    for token in &written.all {
        let starts: &[&str] = if token.table == TableName::Sizes {
            &["text-", "size-", "spacing-", "radius-"]
        } else {
            &["color-text-", "color-background-", "color-border-"]
        };
        let mut starts = starts.iter();
        assert!(
            starts.any(|start| token.name.starts_with(start)),
            "{}",
            token.name
        );
    }
}

#[test]
fn a_name_that_starts_otherwise_is_named() {
    for name in ["panel", "size-panel"] {
        assert_eq!(faults_with_a_color(name), [fault_of(name)]);
    }
    for name in ["width-list", "color-text-list"] {
        assert_eq!(faults_with_a_size(name), [fault_of(name)]);
    }
}

#[test]
fn a_name_of_another_form_is_named() {
    for name in [
        "color-text--quiet",
        "color-text-quiet-",
        "color-text-Quiet",
        "color-text-quiet_2",
        "color-text-",
    ] {
        assert_eq!(faults_with_a_color(name), [fault_of(name)]);
    }
}

#[test]
fn a_name_may_hold_a_digit() {
    assert_eq!(
        faults_with_a_color("color-text-quiet2"),
        Vec::<String>::new()
    );
}
