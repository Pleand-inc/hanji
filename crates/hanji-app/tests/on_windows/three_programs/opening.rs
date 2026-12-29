#![cfg(test)]

use std::fs;

use winsafe::EnumWindows;

use super::person::Person;
use crate::stage::HOLDER;
use crate::windows_of_a_process::visible_windows_of;

const CLASSES_OF_A_CONSOLE: [&str; 2] = ["ConsoleWindowClass", "CASCADIA_HOSTING_WINDOW_CLASS"];

fn consoles_on_the_screen() -> usize {
    let mut consoles = 0;
    EnumWindows(|window| {
        let class = window.GetClassName().unwrap_or_default();
        if window.IsWindowVisible() && CLASSES_OF_A_CONSOLE.contains(&class.as_str()) {
            consoles += 1;
        }
        true
    })
    .unwrap();
    consoles
}

#[test]
fn a_start_from_the_explorer_opens_the_one_window_of_hanji_and_no_console() {
    let mut person = Person::at_the_keyboard("explorer");
    let consoles_before = consoles_on_the_screen();
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    let programs = person.programs_that_run();
    let windows: Vec<(&str, usize)> = programs
        .iter()
        .map(|(name, process)| (name.as_str(), visible_windows_of(*process).len()))
        .collect();
    let expected = [
        ("hanji-app.exe", 0),
        ("hanji-holder.exe", 0),
        ("hanji.exe", 1),
    ];
    assert_eq!(windows, expected);
    assert_eq!(consoles_on_the_screen(), consoles_before);
}

#[test]
fn a_start_from_the_explorer_follows_the_option_of_the_file_as_it_is_then() {
    let mut person = Person::at_the_keyboard("starts-maximised");
    for (line, is_maximised) in [
        ("set start-maximised on", true),
        ("set start-maximised off", false),
    ] {
        person.stage.runs_cmd_with_the_lines(line);
        let seen = person.starts_hanji_and_sees_whether_it_is_maximised();
        assert_eq!(seen, is_maximised, "{line}");
        person.closes_the_window();
    }
}

#[test]
fn the_first_start_of_hanji_starts_the_holder_beside_it_and_shows_a_tab() {
    let mut person = Person::at_the_keyboard("first-start-of-hanji");
    person.stage.has_another_holder_on_its_path();
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    assert_eq!(
        person.stage.program_of_the_holder(),
        fs::canonicalize(person.stage.programs.join(HOLDER)).unwrap()
    );
    person.types_the_line("echo typed-in-the-first-tab");
    tab.until_it_has_the_line("typed-in-the-first-tab");
}

#[test]
fn hanji_that_is_opened_again_is_at_the_same_shell_after_a_close_and_after_the_end_of_its_app() {
    let mut person = Person::at_the_keyboard("hanji-opened-again");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.types_the_line("set kept-by=the-same-shell");
    person.types_the_line("echo before-the-close");
    tab.until_it_has_the_line("before-the-close");
    let holder = person.stage.holder();

    person.closes_the_window();
    let mut tab = person.opens_hanji();
    tab.until_it_has_the_line("before-the-close");
    person.types_the_line("echo %kept-by%");
    tab.until_it_has_the_line("the-same-shell");
    assert_eq!(person.stage.holder(), holder);

    person.ends_the_app_from_outside();
    let mut tab = person.opens_hanji();
    tab.until_it_has_the_line("before-the-close");
    person.types_the_line("echo still-%kept-by%");
    tab.until_it_has_the_line("still-the-same-shell");
    assert_eq!(person.stage.holder(), holder);
}
