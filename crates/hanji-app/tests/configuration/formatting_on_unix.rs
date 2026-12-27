#![cfg(test)]

use std::fs::{self, Permissions};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Output};

use crate::tools::{TIDY, UNTIDY, format, path_in};
use crate::world::Home;

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-app");
const SIGNAL_AT_THE_LIMIT_OF_A_FILE: i32 = 25;

fn format_with_files_of_8_kibibytes_at_most(home: &Home, at_the_limit: &str) -> Output {
    let script = format!("ulimit -f 8; {at_the_limit}; exec \"$0\" format \"$1\"");
    Command::new("/bin/sh")
        .args(["-c", &script, PROGRAM, &path_in(home, "keys.scm")])
        .env("HOME", &home.path)
        .output()
        .unwrap()
}

fn files_in(home: &Home) -> Vec<String> {
    let entries = fs::read_dir(home.configuration()).unwrap();
    entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect()
}

#[test]
fn a_file_that_cannot_be_written_whole_keeps_every_byte_and_is_named() {
    let home = Home::named("format-no-room");
    let untidy = UNTIDY.repeat(4_096);
    home.write("keys.scm", &untidy);

    let output = format_with_files_of_8_kibibytes_at_most(&home, "trap '' XFSZ");

    let errors = String::from_utf8(output.stderr).unwrap();
    assert!(errors.contains("keys.scm: "), "{errors}");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(home.text_of("keys.scm"), untidy);
    assert_eq!(files_in(&home), ["keys.scm"]);
}

#[test]
fn a_file_is_whole_after_the_command_is_ended_while_it_writes() {
    let home = Home::named("format-ended");
    let untidy = UNTIDY.repeat(4_096);
    home.write("keys.scm", &untidy);

    let output = format_with_files_of_8_kibibytes_at_most(&home, "trap - XFSZ");

    assert_eq!(output.status.signal(), Some(SIGNAL_AT_THE_LIMIT_OF_A_FILE));
    assert_eq!(home.text_of("keys.scm"), untidy);
    format(&home, &[]);
    assert_eq!(home.text_of("keys.scm"), TIDY.repeat(4_096));
    assert_eq!(files_in(&home), ["keys.scm"]);
}

#[test]
fn a_formatted_file_keeps_its_permissions() {
    let home = Home::named("format-permissions");
    home.write("keys.scm", UNTIDY);
    let file = path_in(&home, "keys.scm");
    fs::set_permissions(&file, Permissions::from_mode(0o640)).unwrap();

    format(&home, &[]);

    let mode = fs::metadata(&file).unwrap().permissions().mode();
    assert_eq!(home.text_of("keys.scm"), TIDY);
    assert_eq!(mode & 0o777, 0o640);
}

#[test]
fn a_file_that_may_only_be_read_is_named_and_left() {
    let home = Home::named("format-read-only");
    home.write("keys.scm", UNTIDY);
    let file = path_in(&home, "keys.scm");
    fs::set_permissions(&file, Permissions::from_mode(0o444)).unwrap();

    let output = format(&home, &[]);

    assert!(output.errors.contains("keys.scm: "), "{}", output.errors);
    assert_eq!(output.status, 1);
    assert_eq!(home.text_of("keys.scm"), UNTIDY);
}

#[test]
fn the_file_behind_a_link_is_formatted_and_the_link_stays() {
    let home = Home::named("format-link");
    fs::create_dir_all(home.configuration()).unwrap();
    let file = home.path.join("hanji.scm");
    let link = home.configuration().join("init.scm");
    fs::write(&file, UNTIDY).unwrap();
    symlink(&file, &link).unwrap();

    format(&home, &[]);

    assert_eq!(fs::read_to_string(&file).unwrap(), TIDY);
    assert_eq!(fs::read_link(&link).unwrap(), file);
}

#[test]
fn a_file_that_is_missing_or_closed_is_named_and_the_others_are_formatted() {
    let home = Home::named("format-closed");
    home.write("closed.scm", UNTIDY);
    home.write("keys.scm", UNTIDY);
    let [missing, closed, keys] =
        ["missing.scm", "closed.scm", "keys.scm"].map(|file| path_in(&home, file));
    fs::set_permissions(&closed, Permissions::from_mode(0o000)).unwrap();

    let output = format(&home, &[&missing, &closed, &keys]);

    let named: Vec<bool> = [&missing, &closed, &keys]
        .iter()
        .map(|path| output.errors.contains(path.as_str()))
        .collect();
    assert_eq!(named, [true, true, false], "{}", output.errors);
    assert_eq!(home.text_of("keys.scm"), TIDY);
    assert_eq!(output.status, 1);
}
