#![cfg(test)]

use std::io::Write;
use std::process::{Command, Output, Stdio};

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-enclave");

fn told(arguments: &[&str], request: &[u8]) -> Output {
    let mut program = Command::new(PROGRAM)
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    program
        .stdin
        .take()
        .unwrap()
        .write_all(request)
        .unwrap_or_default();
    program.wait_with_output().unwrap()
}

#[test]
fn it_says_its_version() {
    let output = told(&["--version"], &[]);
    let line = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(line.starts_with(concat!("hanji-enclave ", env!("CARGO_PKG_VERSION"), " ")));
}

#[test]
fn it_refuses_other_words_and_what_is_no_request() {
    for (arguments, request) in [(["--help"].as_slice(), [].as_slice()), (&[], &[9])] {
        let output = told(arguments, request);
        assert_eq!(output.status.code(), Some(10));
        assert_eq!(output.stdout, b"");
        assert_ne!(output.stderr, b"");
    }
}

#[cfg(windows)]
#[test]
fn a_computer_without_windows_hello_says_so_and_makes_no_key() {
    let there = told(&[], &[5]);
    assert!(there.status.success());
    if there.stdout == [0] {
        let made = told(&[], &[1, 0, 0, 0, 1, 1]);
        assert_eq!(made.status.code(), Some(11));
        assert_eq!(made.stdout, b"");
    }
}
