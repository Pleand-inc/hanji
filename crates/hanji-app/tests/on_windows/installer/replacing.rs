#![cfg(test)]

use std::fs::{self, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;

use super::computer::{
    Computer, apps_of_the_user, end_of, folder_of_the_replaced, installed_folder,
    marks_of_the_installed_files, what_is_installed,
};
use super::made::{GIVEN_FILES, Made, NOTICES};
use super::question::BoxOnTheScreen;

const SHARED_WITH_NOBODY: u32 = 0;
const FILES_THAT_ARE_MISSING: [&str; 2] = ["hanji-app.exe", "conpty.dll"];
const TEXT_OF_A_FILE_THAT_IS_HELD: &str =
    "hanji를 설치하지 못했어요. 쓰던 버전은 그대로예요. 잠시 뒤에 다시 시도해 주세요";

fn assert_only_this_one_is_installed(made: &Made) {
    assert_eq!(marks_of_the_installed_files(), made.marks());
    assert_eq!(apps_of_the_user(), [format!("hanji {}", made.version())]);
    assert!(!folder_of_the_replaced().exists());
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn an_installer_puts_its_version_in_the_place_of_a_lower_and_of_a_higher_one() {
    let of_this_run = Made::of_this_run();
    let computer = Computer::with_the_installed("replacing", &of_this_run);

    for made in [&Made::of_a_higher_version(), &of_this_run] {
        computer.installs(made);

        assert_only_this_one_is_installed(made);
    }
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn a_file_that_another_program_holds_leaves_the_installed_version_whole_and_says_so() {
    let computer = Computer::with_the_installed("held", &Made::of_this_run());
    let before = what_is_installed();
    let held = OpenOptions::new()
        .read(true)
        .share_mode(SHARED_WITH_NOBODY)
        .open(installed_folder().join("OpenConsole.exe"))
        .unwrap();

    let installer = computer.starts_the_installer(&Made::of_a_higher_version(), &[]);
    let told = BoxOnTheScreen::awaited();
    let texts = told.texts();
    assert!(texts.contains(&TEXT_OF_A_FILE_THAT_IS_HELD), "{texts:?}");
    told.gets_the_answer("확인");

    assert!(!end_of(installer, &computer.log()).success());
    drop(held);
    assert_eq!(what_is_installed(), before);
    assert!(!folder_of_the_replaced().exists());
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn an_installer_completes_a_folder_that_an_earlier_one_left_without_two_files() {
    let computer = Computer::with_the_installed("broken-off", &Made::of_this_run());
    let replaced = folder_of_the_replaced().join("1");
    fs::create_dir_all(&replaced).unwrap();
    for name in GIVEN_FILES.into_iter().chain([NOTICES]) {
        fs::copy(installed_folder().join(name), replaced.join(name)).unwrap();
    }
    for name in FILES_THAT_ARE_MISSING {
        fs::remove_file(installed_folder().join(name)).unwrap();
    }

    let made = Made::of_a_higher_version();
    computer.installs(&made);

    assert_only_this_one_is_installed(&made);
}
