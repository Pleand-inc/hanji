#![cfg(test)]

use std::fs;

use crate::stage::{FILES_OF_THE_CONSOLE_HOST, HOLDER, Stage};
use crate::window::{ENTER, Window};

fn types_before_the_close(window: &mut Window) {
    window.until_it_shows_a_prompt();
    window.types_the_line("set kept-by=the-same-shell");
    window.types_the_line("echo before-the-close");
    window.until_it_shows_the_line("before-the-close");
}

fn shows_the_same_shell(window: &mut Window) {
    window.until_it_shows_the_line("before-the-close");
    window.types_the_line("echo %kept-by%");
    window.until_it_shows_the_line("the-same-shell");
}

#[test]
fn the_first_start_starts_the_holder_beside_the_app_and_none_of_the_path() {
    let mut stage = Stage::named("first-start");
    stage.has_another_holder_on_its_path();

    let mut window = stage.opens_a_window();
    window.until_it_shows_a_prompt();

    assert_eq!(
        stage.program_of_the_holder(),
        fs::canonicalize(stage.programs.join(HOLDER)).unwrap()
    );
    assert!(!stage.room.at("local").join("hanji").exists());
}

#[test]
fn a_start_without_a_chosen_folder_asks_once_and_enter_starts_the_tab_in_the_folder_of_the_user() {
    let mut stage = Stage::named("asks-for-the-folder");
    let home = stage.room.at("home");
    fs::create_dir(&home).unwrap();
    stage.environment.push(("USERPROFILE", home.into()));
    stage.has_no_folder_for_its_tabs();
    let mut window = stage.opens_a_window();
    window.until_it_shows_the_label("시작할까요?");

    window.strikes(ENTER, &[]);

    window.until_it_shows_a_prompt();
    window.types_the_line("for %i in (\"%cd%\") do @echo in-%~nxi");
    window.until_it_shows_the_line("in-home");
    assert!(window.closes().unwrap().success());
    stage.ends_the_holder();
    let mut window = stage.opens_a_window();
    window.until_it_shows_a_prompt();
}

#[test]
fn a_window_that_is_opened_again_shows_the_same_shell_of_the_same_holder() {
    let stage = Stage::named("opened-again");
    let mut window = stage.opens_a_window();
    types_before_the_close(&mut window);
    let holder = stage.holder();

    assert!(window.closes().unwrap().success());
    let mut window = stage.opens_a_window();
    shows_the_same_shell(&mut window);

    window.loses_its_app();
    let mut window = stage.opens_a_window();
    window.until_it_shows_the_line("the-same-shell");
    window.types_the_line("echo still-%kept-by%");
    window.until_it_shows_the_line("still-the-same-shell");
    assert_eq!(stage.holder(), holder);
}

#[test]
fn what_is_typed_right_before_the_close_reaches_the_shell() {
    let stage = Stage::named("typed-last");
    let mut window = stage.opens_a_window();
    window.until_it_shows_a_prompt();

    window.types_the_line("echo typed-at-%OS%");
    assert!(window.closes().unwrap().success());

    let mut window = stage.opens_a_window();
    window.until_it_shows_the_line("typed-at-Windows_NT");
}

#[test]
fn the_programs_of_a_stage_stand_with_the_two_files_of_the_console_host() {
    let stage = Stage::named("with-the-host");
    for name in FILES_OF_THE_CONSOLE_HOST {
        assert!(stage.programs.join(name).is_file(), "{name}");
    }
}
