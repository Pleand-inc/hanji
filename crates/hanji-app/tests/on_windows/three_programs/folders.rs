#![cfg(test)]

use std::fs;

use super::person::{CMD, Person};
use super::tab::Tab;

const E: u16 = 0x12;

fn end_of_a_prompt_in(person: &Person, folder: &str) -> String {
    let room = person.stage.room.path().file_name().unwrap();
    format!(r"\{}\{folder}>", room.to_str().unwrap())
}

fn as_a_text_of_the_configuration(person: &Person, folder: &str) -> String {
    let path = person.stage.room.at(folder);
    path.to_str().unwrap().replace('\\', "\\\\")
}

fn a_new_tab_is_in(folder: &str, line: impl FnOnce(&Person) -> String) {
    let mut person = Person::at_the_keyboard("folder-of-a-new-tab");
    let home = person.stage.room.at("home");
    fs::create_dir_all(home.join("work")).unwrap();
    fs::create_dir(person.stage.room.at("my work")).unwrap();
    person.stage.environment.push(("USERPROFILE", home.into()));
    let line = line(&person);
    person.stage.runs_cmd_with_the_lines(&line);
    let mut first = person.opens_hanji();
    first.until_it_shows_a_prompt();

    let mut tab = person.opens_a_tab(1);

    tab.until_its_prompt_ends_with(&end_of_a_prompt_in(&person, folder));
}

#[test]
fn a_path_on_a_drive_is_the_folder_of_a_new_tab_with_either_slash() {
    a_new_tab_is_in("my work", |person| {
        let folder = as_a_text_of_the_configuration(person, "my work");
        format!("set new-tab-folder \"{folder}\"")
    });
    a_new_tab_is_in("my work", |person| {
        let folder = as_a_text_of_the_configuration(person, "my work").replace("\\\\", "/");
        format!("set new-tab-folder \"{folder}\"")
    });
}

#[test]
fn a_path_that_starts_with_the_sign_of_the_home_is_in_the_folder_of_the_user() {
    for (written, folder) in [
        ("~", "home"),
        (r"~\\work", r"home\work"),
        ("~/work", r"home\work"),
    ] {
        a_new_tab_is_in(folder, |_| format!("set new-tab-folder \"{written}\""));
    }
}

#[test]
fn a_key_that_opens_a_tab_in_a_folder_of_windows_opens_it_there() {
    let mut person = Person::at_the_keyboard("folder-of-a-command");
    fs::create_dir(person.stage.room.at("work")).unwrap();
    let folder = as_a_text_of_the_configuration(&person, "work");
    let line = format!("bind cmd+e open-tab-in \"{folder}\"");
    person.stage.runs_cmd_with_the_lines(&line);
    let mut first = person.opens_hanji();
    first.until_it_shows_a_prompt();

    person.strikes_with(CMD, E);

    let mut tab = Tab::at(&person.stage, 1);
    tab.until_its_prompt_ends_with(&end_of_a_prompt_in(&person, "work"));
}

#[test]
fn the_view_names_the_first_file_in_a_folder_outside_the_folder_of_the_user() {
    let mut person = Person::at_the_keyboard("path-of-the-first-file");
    let first_file = as_a_text_of_the_configuration(&person, r"roaming\hanji\init.scm");
    let names_the_tab_by_the_file = format!(
        "
(define-command 'name-by-the-file
  (lambda ()
    (name-tab
      (get (view) :selected)
      (if (equal? (get (view) :first-file) \"{first_file}\") \"the first file\" \"another file\"))))
(bind-key \"cmd+e\" 'name-by-the-file)"
    );
    person
        .stage
        .configures("init.scm", &names_the_tab_by_the_file);
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    person.strikes_with(CMD, E);

    tab.until_its_name_is("the first file");
}

#[test]
fn the_tab_for_the_settings_is_in_the_folder_of_the_configuration_that_hanji_reads() {
    let mut person = Person::at_the_keyboard("folder-of-the-configuration");
    let line = "bind cmd+e open-settings-agent";
    person.stage.runs_cmd_with_the_lines(line);
    let mut first = person.opens_hanji();
    first.until_it_shows_a_prompt();

    person.strikes_with(CMD, E);

    let mut tab = Tab::at(&person.stage, 1);
    tab.until_its_prompt_ends_with(&end_of_a_prompt_in(&person, r"roaming\hanji"));
    let folder = person.stage.room.at("roaming").join("hanji");
    for file in ["hanjirc", "init.scm", "AGENTS.md", "CLAUDE.md"] {
        assert!(folder.join(file).exists(), "{file}");
    }
}
