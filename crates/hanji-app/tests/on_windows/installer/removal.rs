#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use super::computer::{
    Computer, apps_of_the_user, end_of, entries_of_the_user, file_of_the_settings,
    folder_of_the_replaced, folder_of_the_tabs, installed_folder, marks_of_the_installed_files,
    name_in_the_key_of_the_notifications, what_is_installed, write_the_key_of_the_notifications,
};
use super::made::Made;
use super::processes::{
    consoles_of_hanji, count_of_cmd_in, holder_and_its_programs, programs_of_hanji, runs,
};
use super::question::BoxOnTheScreen;
use crate::room::Room;
use crate::stage::{Stage, wait_until};
use crate::starts_of_the_user::{another_start_at_the_sign_in, start_of_hanji_at_the_sign_in};

const QUESTION: &str =
    "hanji를 제거할까요? 열린 탭의 프로그램이 모두 끝나요. 탭 기록과 설정은 남아요";
const NO: &str = "&No";
const START: &str = "hanji.exe --start-the-holder";
const EACH_START_THAT_ASKS: [&[&str]; 2] = [&[], &["/SILENT"]];

#[test]
#[ignore = "it changes the hanji of the user"]
fn a_removal_without_a_question_ends_the_tabs_and_leaves_the_records_and_the_settings() {
    let mut computer = Computer::with_the_installed("removed", &Made::of_this_run());
    let mut tab = computer.opens_hanji_and_prints("before-the-removal");
    tab.until_it_shows_a_prompt();
    let running = holder_and_its_programs(&computer.holder());
    assert_eq!(count_of_cmd_in(&running), 1, "{running:?}");
    another_start_at_the_sign_in(START);
    computer.installs(&Made::of_a_higher_version());
    assert!(folder_of_the_replaced().is_dir());
    assert_eq!(start_of_hanji_at_the_sign_in(), START);
    write_the_key_of_the_notifications();
    let settings = fs::read(file_of_the_settings()).unwrap();

    let status = computer.is_uninstalled_without_a_question();

    assert!(status.success(), "{status}");
    assert_eq!(programs_of_hanji(), Vec::<String>::new());
    assert!(!running.iter().any(|process| runs(process)), "{running:?}");
    wait_until("the end of the installed folder", || {
        !installed_folder().exists()
    });
    assert_eq!(entries_of_the_user(), Vec::<PathBuf>::new());
    assert_eq!(apps_of_the_user(), Vec::<String>::new());
    assert_eq!(name_in_the_key_of_the_notifications(), "");
    assert_eq!(start_of_hanji_at_the_sign_in(), "");
    assert_eq!(fs::read(file_of_the_settings()).unwrap(), settings);
    let records = fs::read_to_string(folder_of_the_tabs().join("records.json")).unwrap();
    assert!(records.contains("cmd.exe"), "{records}");
    let logs = folder_of_the_tabs().join("logs");
    assert!(logs.join("holder.log").is_file());
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn a_removal_goes_past_the_holder_of_another_folder() {
    let made = Made::of_this_run();
    let computer = Computer::with_the_installed("removed-beside", &made);
    let room = Room::for_the_test("beside");
    let tabs = room.at("held");
    let other = Stage::in_the_room(room, made.folder_of_the_files(), tabs);
    let mut window = other.opens_a_window();
    window.until_it_shows_a_prompt();
    let running = holder_and_its_programs(&other.holder());
    assert_eq!(count_of_cmd_in(&running), 1, "{running:?}");

    assert!(computer.is_uninstalled_without_a_question().success());

    assert_eq!(holder_and_its_programs(&other.holder()), running);
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn a_no_to_the_question_leaves_the_programs_and_the_installed_hanji_as_they_are() {
    let mut computer = Computer::with_the_installed("asked", &Made::of_this_run());
    computer.opens_hanji_at_a_prompt();
    write_the_key_of_the_notifications();
    another_start_at_the_sign_in(START);
    let running = holder_and_its_programs(&computer.holder());
    assert_eq!(count_of_cmd_in(&running), 1, "{running:?}");
    let before = (programs_of_hanji(), running, what_is_installed());

    for words in EACH_START_THAT_ASKS {
        let uninstaller = computer.starts_the_uninstaller(words);
        BoxOnTheScreen::that_says(QUESTION).gets_the_answer(NO);
        end_of(uninstaller, &computer.log());

        let running = holder_and_its_programs(&computer.holder());
        assert_eq!((programs_of_hanji(), running, what_is_installed()), before);
    }
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn the_question_is_asked_also_when_no_program_of_hanji_runs() {
    let computer = Computer::with_the_installed("asked-at-rest", &Made::of_this_run());
    let before = marks_of_the_installed_files();
    assert_eq!(programs_of_hanji(), Vec::<String>::new());
    assert_eq!(consoles_of_hanji(), Vec::<String>::new());

    for words in EACH_START_THAT_ASKS {
        let uninstaller = computer.starts_the_uninstaller(words);

        let asked = BoxOnTheScreen::that_says(QUESTION);
        assert_eq!(marks_of_the_installed_files(), before);
        asked.gets_the_answer(NO);
        end_of(uninstaller, &computer.log());
    }
}
