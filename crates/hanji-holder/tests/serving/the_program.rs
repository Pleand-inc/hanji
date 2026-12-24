#![cfg(test)]

use std::env;
use std::fs;
use std::process::{self, Command, Output};

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-holder");

fn told_by(words: &[&str]) -> Output {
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
    ] {
        let told = told_by(words);
        assert!(!told.status.success(), "{words:?}");
        assert!(!told.stderr.is_empty(), "{words:?}");
    }
}

#[test]
fn a_trial_of_what_is_no_state_tells_that_it_is_not_read() {
    let told = told_by(&["--trial"]);
    assert_eq!(told.stdout, b"state-not-read\n");
    assert!(told.status.success());
}

#[test]
fn a_new_version_to_which_nothing_was_handed_on_serves_nobody() {
    let folder = env::temp_dir().join(format!("hs-{}-nothing", process::id()));
    fs::create_dir_all(&folder).unwrap();
    let told = told_by(&["--take-over", "--folder", folder.to_str().unwrap()]);
    let sockets = fs::exists(folder.join("holder.sock")).unwrap();
    fs::remove_dir_all(&folder).unwrap();
    assert!(!told.status.success());
    assert_ne!(told.stderr, [0_u8; 0]);
    assert!(!sockets);
}

#[test]
fn a_step_of_a_start_without_its_order_runs_nothing() {
    for word in ["start", "start-command"] {
        assert!(!told_by(&[word]).status.success(), "{word}");
    }
}
