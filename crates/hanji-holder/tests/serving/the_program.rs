#![cfg(test)]

use std::process::{Command, Output};

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-holder");

pub fn told_by(words: &[&str]) -> Output {
    Command::new(PROGRAM).args(words).output().unwrap()
}

#[test]
fn it_tells_its_version_and_the_commit_of_its_build() {
    let told = told_by(&["--version"]);
    let line = String::from_utf8(told.stdout).unwrap();
    let commit = option_env!("HANJI_COMMIT").unwrap_or("unbuilt");
    assert_eq!(
        line,
        format!("hanji-holder {} {commit}\n", env!("CARGO_PKG_VERSION"))
    );
    assert!(told.status.success());
}

#[test]
fn a_word_that_it_does_not_know_starts_no_holder() {
    for words in [
        &["--verbose"][..],
        &["--ends-with-its-input", "--verbose"],
        &["--folder"],
        &["--ends-with-its-input", "--home", "/home/person"],
    ] {
        let told = told_by(words);
        assert!(!told.status.success(), "{words:?}");
        assert!(!told.stderr.is_empty(), "{words:?}");
    }
}
