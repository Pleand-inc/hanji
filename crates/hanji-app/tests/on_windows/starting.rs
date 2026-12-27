#![cfg(test)]

use std::env;
use std::fs;

use hanji_configuration::pipe::told::Modifier;

use crate::stage::{HOLDER, Stage};
use crate::window::Window;

const CODE_OF_Y: u16 = 0x10;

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
    let of_the_path = stage.room.at("of-the-path");
    fs::create_dir(&of_the_path).unwrap();
    fs::copy(stage.programs.join(HOLDER), of_the_path.join(HOLDER)).unwrap();
    let before = env::var_os("PATH").unwrap();
    let folders = [of_the_path].into_iter().chain(env::split_paths(&before));
    let path = env::join_paths(folders).unwrap();
    stage.environment.push(("PATH", path));

    let mut window = stage.opens_a_window();
    window.until_it_shows_a_prompt();

    assert_eq!(
        stage.program_of_the_holder(),
        fs::canonicalize(stage.programs.join(HOLDER)).unwrap()
    );
    assert!(!stage.room.at("local").join("hanji").exists());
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
fn a_paste_that_the_window_does_not_answer_holds_no_typing_back() {
    let stage = Stage::named("paste");
    let bound = "(define-command 'put (lambda () (paste))) (bind-key \"ctrl+y\" 'put)";
    stage.configures("init.scm", bound);
    let mut window = stage.opens_a_window();
    window.until_it_shows_a_prompt();

    window.strikes((CODE_OF_Y, "y"), &[Modifier::Control]);
    window.types_the_line("echo after-the-paste-%OS%");

    window.until_it_shows_the_line("after-the-paste-Windows_NT");
}
