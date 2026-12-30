#![cfg(test)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::process::Command;

use super::made::{FOLDER_OF_THE_KEPT_LICENSES, LIBRARY_WITHOUT_A_LICENSE, Made, repository};

const PROGRAMS: [&str; 4] = [
    "hanji-window",
    "hanji-app",
    "hanji-holder",
    "hanji-enclave",
];
const TARGET: &str = "x86_64-pc-windows-msvc";
const RULE: &str =
    "\n================================================================================\n";
const LINES_OF_A_HEADING: usize = 2;
const START_OF_AN_OWN_PACKAGE: &str = "hanji-";
const STANDARD_LIBRARY: &str = "standard library of Rust";
const LIBRARIES_THAT_NO_PROGRAM_LINKS: [&str; 3] = ["cap", "syn", "nix"];
const WORDS_OF_A_LICENSE: [&str; 2] = ["permission", "license"];

fn answer_of(program: &str, words: &[&str]) -> String {
    let told = Command::new(program)
        .args(words)
        .current_dir(repository())
        .output()
        .unwrap();
    assert!(told.status.success(), "{told:?}");
    String::from_utf8(told.stdout).unwrap()
}

fn libraries_that_are_linked_by(program: &str) -> BTreeSet<String> {
    let edges = ["--edges", "normal,no-proc-macro"];
    let form = ["--prefix", "none", "--format", "{p}"];
    let mut words = vec!["tree", "--locked", "--target", TARGET, "--package", program];
    words.extend(edges.into_iter().chain(form));
    answer_of("cargo", &words)
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with(START_OF_AN_OWN_PACKAGE))
        .map(|line| {
            let words: Vec<&str> = line.split(' ').take(2).collect();
            words.join(" ").replacen(" v", " ", 1)
        })
        .collect()
}

fn is_the_heading_of_a_library(part: &str) -> bool {
    part.lines().count() == LINES_OF_A_HEADING
}

fn texts_of_the_libraries_in(notices: &str) -> BTreeMap<String, String> {
    let begun = format!("\n{notices}");
    let mut parts = begun.split(RULE);
    assert_eq!(parts.next(), Some(""));
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    let mut name = String::new();
    for part in parts {
        if is_the_heading_of_a_library(part) {
            part.lines().next().unwrap().clone_into(&mut name);
            assert!(!texts.contains_key(&name), "{name} is there twice");
            texts.insert(name.clone(), String::new());
        } else {
            texts.get_mut(&name).unwrap().push_str(part);
        }
    }
    texts
}

#[test]
#[ignore = "it reads an installer that was made before"]
fn the_notices_name_each_linked_library_once_with_its_version_and_the_texts_of_its_license() {
    let texts = texts_of_the_libraries_in(&Made::of_this_run().text_of_the_notices());
    let mut expected: BTreeSet<String> = PROGRAMS
        .iter()
        .flat_map(|program| libraries_that_are_linked_by(program))
        .collect();
    let release = answer_of("rustc", &["--version"]);
    let version = release.split(' ').nth(1).unwrap();
    expected.insert(format!("{STANDARD_LIBRARY} {version}"));

    let named: BTreeSet<String> = texts.keys().cloned().collect();
    assert_eq!(named, expected);
    for (name, text) in &texts {
        let text = text.to_lowercase();
        let mut words = WORDS_OF_A_LICENSE.iter();
        assert!(words.any(|word| text.contains(word)), "{name}: {text}");
    }
    for name in LIBRARIES_THAT_NO_PROGRAM_LINKS {
        assert!(
            !named
                .iter()
                .any(|named| named.starts_with(&format!("{name} ")))
        );
    }
}

#[test]
#[ignore = "it reads an installer that was made before"]
fn a_library_without_a_license_in_its_package_has_the_text_that_the_repository_keeps() {
    let texts = texts_of_the_libraries_in(&Made::of_this_run().text_of_the_notices());
    let [name, version] = LIBRARY_WITHOUT_A_LICENSE;
    let kept = repository()
        .join(FOLDER_OF_THE_KEPT_LICENSES)
        .join(format!("{name}-{version}"))
        .join("LICENSE-MIT");

    let text = &texts[&format!("{name} {version}")];

    assert_eq!(text.trim(), fs::read_to_string(kept).unwrap().trim());
}
