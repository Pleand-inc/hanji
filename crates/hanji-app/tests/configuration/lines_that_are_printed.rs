#![cfg(test)]

use std::process::{Command, Output};

use crate::home_of_a_program::give_the_home;
use crate::world::Home;

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-app");
#[cfg(windows)]
const OPTIONS: usize = 11;
#[cfg(not(windows))]
const OPTIONS: usize = 12;
const TOKENS: usize = 25;
const COLOURS_OF_THE_TERMINALS: usize = 20;

fn run(home: &Home, arguments: &[&str]) -> Output {
    let mut command = Command::new(PROGRAM);
    command.args(arguments);
    give_the_home(&mut command, &home.path);
    command.output().unwrap()
}

fn text_of(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn the_lines_are_those_of_the_default_configuration_beside_files_of_the_person() {
    let home = Home::named("lines-command");
    let without_files = run(&home, &["lines"]);
    home.write("hanjirc", "set font-size 20");
    home.write("settings.scm", "(set-options! :cursor-shape :bar)");
    home.write(
        "init.scm",
        "(define-command 'review (lambda () #t))\n(bind-key \"cmd+t\" 'review",
    );

    let output = run(&home, &["lines"]);

    assert_eq!(output, without_files);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(text_of(&output.stderr), "");
    let text = text_of(&output.stdout);
    let settings = text.lines().filter(|line| line.starts_with("set "));
    assert_eq!(
        settings.count(),
        OPTIONS + TOKENS + COLOURS_OF_THE_TERMINALS
    );
    for line in [
        "set font-size 14",
        "set cursor-shape block",
        "bind cmd+t new-tab",
    ] {
        assert!(text.lines().any(|held| held == line), "{line}: {text}");
    }
}

#[cfg(windows)]
#[test]
fn the_default_commands_on_windows_are_claude_without_the_settings_of_the_reports() {
    let home = Home::named("lines-of-windows");

    let text = text_of(&run(&home, &["lines"]).stdout);

    let commands = text.lines().filter(|line| line.contains("-command "));
    assert!(
        commands.eq([
            "set new-tab-command claude",
            "set new-tab-resume-command claude --resume {session}"
        ]),
        "{text}"
    );
}

#[test]
fn the_lines_that_are_printed_pass_the_check() {
    let home = Home::named("lines-checked");
    let lines = text_of(&run(&home, &["lines"]).stdout);
    home.write("hanjirc", &lines);

    let output = run(&home, &["check"]);

    assert_eq!(
        (text_of(&output.stdout), text_of(&output.stderr)),
        ("hanjirc\n".to_owned(), String::new())
    );
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn a_word_after_the_command_is_named_and_no_line_is_printed() {
    let home = Home::named("lines-word");

    let output = run(&home, &["lines", "--all"]);

    assert_eq!(text_of(&output.stdout), "");
    assert_eq!(
        text_of(&output.stderr),
        "hanji: `--all` is not known; hanji lines\n"
    );
    assert_eq!(output.status.code(), Some(2));
}
