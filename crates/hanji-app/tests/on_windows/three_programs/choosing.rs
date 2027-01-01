#![cfg(test)]

use std::fs;

use winsafe::{GetLongPathName, HWND};

use super::person::{CMD, Person};
use super::tab::Tab;
use crate::keyboard::ENTER;
use crate::stage::wait_until;
use crate::strokes::{strike, strike_the_extended};
use crate::windows_of_a_process::visible_windows_of;

const O: u16 = 0x18;
const UP_ARROW: u16 = 0x48;
const DOWN_ARROW: u16 = 0x50;
const CLASS_OF_A_MENU: &str = "#32768";
const CLASS_OF_A_DIALOG: &str = "#32770";
const FROM_ABOVE_TO_THE_SECOND_FOLDER: usize = 3;

fn has_a_window_of(person: &Person, class: &str) -> bool {
    let is_of_the_class = |window: &HWND| window.GetClassName().is_ok_and(|name| name == class);
    visible_windows_of(person.process_of_the_window())
        .iter()
        .any(is_of_the_class)
}

fn opens_the_menu_of_folders(person: &Person) {
    person.strikes_with(CMD, O);
    wait_until("a menu", || has_a_window_of(person, CLASS_OF_A_MENU));
}

fn is_in_the_other_folder(person: &Person, place: usize) {
    let mut tab = Tab::at(&person.stage, place);
    let room = person.stage.room.path().file_name().unwrap();
    tab.until_its_prompt_ends_with(&format!(r"\{}\home\other>", room.to_str().unwrap()));
}

#[test]
fn a_folder_of_the_menu_and_one_of_the_panel_open_a_tab_there() {
    let mut person = Person::at_the_keyboard("chosen-folders");
    let home = person.stage.room.at("home");
    fs::create_dir_all(home.join("work")).unwrap();
    fs::create_dir_all(home.join("other")).unwrap();
    fs::create_dir_all(&person.stage.folder).unwrap();
    let kept = person.stage.folder.join("folders");
    fs::write(&kept, r#"["~/other"]"#).unwrap();
    let home_in_long_names = GetLongPathName(home.to_str().unwrap()).unwrap();
    let variable = ("USERPROFILE", home_in_long_names.into());
    person.stage.environment.push(variable);
    person.stage.starts_its_tabs_in(r"~\\work");
    let mut first = person.opens_hanji();
    first.until_it_shows_a_prompt();

    opens_the_menu_of_folders(&person);
    for _ in 0..FROM_ABOVE_TO_THE_SECOND_FOLDER {
        person.strikes(|| strike_the_extended(DOWN_ARROW));
    }
    person.strikes(|| strike(ENTER));
    is_in_the_other_folder(&person, 1);

    opens_the_menu_of_folders(&person);
    person.strikes(|| strike_the_extended(UP_ARROW));
    person.strikes(|| strike(ENTER));
    wait_until("a folder panel", || {
        has_a_window_of(&person, CLASS_OF_A_DIALOG)
    });
    person.strikes(|| strike(ENTER));
    is_in_the_other_folder(&person, 2);

    assert_eq!(fs::read_to_string(kept).unwrap(), r#"["~/other","~/work"]"#);
}
