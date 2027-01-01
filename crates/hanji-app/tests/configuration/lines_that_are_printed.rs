#![cfg(test)]

use std::process::{Command, Output};

use crate::home_of_a_program::give_the_home;
use crate::world::Home;

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-app");
#[cfg(windows)]
const OPTIONS: usize = 18;
#[cfg(not(windows))]
const OPTIONS: usize = 19;
const TOKENS: usize = 66;
const COLOURS_OF_THE_TERMINALS: usize = 23;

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
        "set relay off",
        "bind cmd+t new-tab",
    ] {
        assert!(text.lines().any(|held| held == line), "{line}: {text}");
    }
}

#[cfg(windows)]
#[test]
fn the_default_commands_on_windows_report_through_the_holder_of_their_terminal() {
    use hanji_configuration::lines::writing::lines_of_the_default;
    use hanji_configuration::shipped::{ClaudeCommands, Shipped};

    use crate::world::language;

    let home = Home::named("lines-of-windows");
    let folder = home.path.join("AppData").join("Local").join("hanji");
    let hook = format!(
        "\"$HANJI_HOLDER\" report --folder '{}' --home \"$HOME\"",
        folder.display()
    );
    let reporting = Shipped::with_the_default(ClaudeCommands::reporting_through(&hook));
    let is_of_a_command =
        |line: &&str| line.starts_with("set new-tab-") && line.contains("command ");

    let text = text_of(&run(&home, &["lines"]).stdout);

    let expected = lines_of_the_default((&language(), &reporting)).unwrap();
    let expected: Vec<&str> = expected
        .iter()
        .map(String::as_str)
        .filter(is_of_a_command)
        .collect();
    assert_eq!(expected.len(), 2, "{expected:?}");
    let commands: Vec<&str> = text.lines().filter(is_of_a_command).collect();
    assert_eq!(commands, expected);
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
