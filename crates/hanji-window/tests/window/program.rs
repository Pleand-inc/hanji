#![cfg(test)]

use std::process::Command;

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji");

#[test]
fn the_version_is_told_in_one_line() {
    let output = Command::new(PROGRAM).arg("--version").output().unwrap();
    assert!(output.status.success());
    let commit = option_env!("HANJI_COMMIT").unwrap_or("unbuilt");
    let expected = format!("hanji {} {commit}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
}

#[cfg(not(windows))]
#[test]
fn on_another_system_it_says_that_it_is_the_program_of_windows() {
    let output = Command::new(PROGRAM).output().unwrap();
    assert!(!output.status.success());
    let errors = String::from_utf8(output.stderr).unwrap();
    assert_eq!(errors.lines().count(), 1);
    assert!(errors.contains("the window program of Windows"));
}
