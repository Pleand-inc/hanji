#![cfg(test)]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use hanji_configuration::pipe::told::Modifier;
use hanji_protocol::answer::Refusal;

use super::shown::{TAKE, stands, started_with, that_asks, that_asks_after_tabs_in};
use crate::as_shipped::click_the_button;
use crate::failed_starts::folders_of_the_openings;
use crate::folders::is_accepted;
use crate::pressed_keys::{ENTER, command, named, with};
use crate::settings::shown::{path_of_the_file, text_of_the_file};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{CHOSEN_FOLDER, World, tabs};

const NOT_SAVED: &str = "설정을 저장하지 못했어요. 디스크의 빈 공간과 폴더의 권한을 확인해 주세요";
const GONE: &str = "폴더를 열 수 없어요: ~/old. 설정에서 새 탭의 폴더를 바꿔 주세요";

fn refuse_the_folder(world: &mut World) {
    world.holder.refuse_the_last(Refusal::FolderMissing {
        folder: "~/old".to_owned(),
    });
    world.settle();
}

fn let_the_person_write_to_the_configuration(world: &World, may_write: bool) {
    let mode = if may_write { 0o700 } else { 0o500 };
    let folder = world.folder.join(".config/hanji");
    fs::set_permissions(folder, Permissions::from_mode(mode)).unwrap();
}

#[test]
fn enter_without_another_key_keeps_the_first_folder_and_opens_the_first_tab_in_it() {
    let mut world = that_asks(0);
    world.press_and_let_go(with(named(ENTER), &[Modifier::Shift]));
    assert!(stands(&world));
    assert!(!path_of_the_file(&world, "settings.scm").exists());

    world.press_and_let_go(named(ENTER));
    assert!(!stands(&world));
    assert_eq!(text_of_the_file(&world, "settings.scm"), CHOSEN_FOLDER);
    assert_eq!(folders_of_the_openings(&world), ["~/"]);
    is_accepted(&mut world);
    world.type_text("a");
    assert_eq!(world.typed(10), "a");
}

#[test]
fn the_button_opens_the_first_tab_and_each_later_one_in_the_chosen_folder() {
    let mut world = that_asks_after_tabs_in(&["~/workspace"], 0);
    click_the_button(&mut world, TAKE);
    assert_eq!(folders_of_the_openings(&world), ["~/workspace"]);
    is_accepted(&mut world);
    world.press_and_let_go(command("t"));
    assert_eq!(folders_of_the_openings(&world), ["~/workspace"]);
}

#[test]
fn the_button_shows_the_tabs_from_before_and_opens_none() {
    let mut world = started_with(tabs(2), &[]);
    fs::write(world.folder.join("h/shown-tab"), "2\n").unwrap();
    world.start_the_app_again();
    assert!(stands(&world));
    click_the_button(&mut world, TAKE);
    for row in ["탭 1", "탭 2"] {
        assert!(world.labels().contains(&row), "{row}");
    }
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(world.session.app.scene.terminals.len(), 1);
    assert_eq!(changes(&world), NO_CHANGE);
}

#[test]
fn the_question_is_not_asked_at_the_start_after_the_choice() {
    let mut world = that_asks(1);
    click_the_button(&mut world, TAKE);
    world.start_the_app_again();
    assert!(!stands(&world));
}

#[test]
fn a_choice_that_cannot_be_kept_opens_the_first_tab_alone_and_is_told() {
    let mut world = that_asks_after_tabs_in(&["~/workspace"], 0);
    fs::create_dir_all(world.folder.join(".config/hanji")).unwrap();
    let_the_person_write_to_the_configuration(&world, false);
    click_the_button(&mut world, TAKE);
    let_the_person_write_to_the_configuration(&world, true);
    assert_eq!(world.notice(), Some(NOT_SAVED));
    assert!(!stands(&world));
    assert_eq!(folders_of_the_openings(&world), ["~/workspace"]);

    is_accepted(&mut world);
    world.press_and_let_go(command("t"));
    assert_eq!(folders_of_the_openings(&world), ["~/"]);
    world.start_the_app_again();
    assert!(stands(&world));
}

#[test]
fn a_chosen_folder_that_is_gone_is_told_over_the_button_for_a_new_tab() {
    let mut world = that_asks_after_tabs_in(&["~/old"], 0);
    click_the_button(&mut world, TAKE);
    refuse_the_folder(&mut world);
    assert!(!stands(&world));
    for label in [GONE, "새 탭"] {
        assert!(world.labels().contains(&label), "{label}");
    }
}

#[test]
fn a_chosen_folder_that_is_gone_is_told_with_tabs_at_the_next_new_one() {
    let mut world = that_asks_after_tabs_in(&["~/old"], 2);
    click_the_button(&mut world, TAKE);
    assert!(world.labels().contains(&"탭 1"));
    assert_eq!(world.notice(), None);
    world.press_and_let_go(command("t"));
    refuse_the_folder(&mut world);
    assert_eq!(world.notice(), Some(GONE));
}
