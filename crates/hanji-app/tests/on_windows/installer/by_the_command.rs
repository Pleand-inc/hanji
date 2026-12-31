#![cfg(test)]

use std::fmt::Write;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use sha2::{Digest, Sha256};

use super::computer::{
    Computer, apps_of_the_user, held_alone, installed_folder, lines_of,
    marks_of_the_installed_files, what_is_installed,
};
use super::made::Made;
use super::processes::programs_of_hanji;
use crate::stage::{APP, wait_until};

const NOT_INSTALLED: &str =
    "hanji를 설치하지 못했어요. 쓰던 버전은 그대로예요. 잠시 뒤에 다시 시도해 주세요";
const INSTALLERS_THAT_RUN: &str =
    "Get-Process hanji-setup* -ErrorAction SilentlyContinue | ForEach-Object { $_.Id }; exit 0";

fn release_in(computer: &Computer, made: &Made) -> PathBuf {
    let release = computer.person.stage.room.at("release");
    fs::create_dir_all(&release).unwrap();
    let bytes = fs::read(made.installer()).unwrap();
    let mut line = String::new();
    for byte in Sha256::digest(&bytes) {
        write!(line, "{byte:02x}").unwrap();
    }
    let name = made.name_of_the_installer();
    fs::write(release.join("SHA256SUMS"), format!("{line}  {name}\n")).unwrap();
    fs::write(release.join(name), bytes).unwrap();
    release
}

fn update_from(release: PathBuf) -> Command {
    let mut command = Command::new(installed_folder().join(APP));
    command.args(["update", "--from"]).arg(release);
    command
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn the_command_installs_a_release_while_a_window_is_open_and_the_window_goes_on() {
    let mut computer = Computer::with_the_installed("by-the-command", &Made::of_this_run());
    let mut tab = computer.opens_hanji_at_a_prompt();
    let programs = programs_of_hanji();
    let after = Made::of_a_higher_version();
    let version = after.version();

    let ended = update_from(release_in(&computer, &after)).output().unwrap();

    assert!(ended.status.success(), "{ended:?}");
    let said = String::from_utf8(ended.stdout).unwrap();
    assert_eq!(
        said.lines().collect::<Vec<_>>(),
        [
            format!("{version} 버전을 설치하고 있어요"),
            format!("hanji를 {version} 버전으로 바꿨어요"),
            format!("hanji를 종료했다가 다시 열면 {version} 버전으로 열려요. 탭은 그대로 있어요"),
            "탭을 맡은 프로그램은 Windows에서 로그아웃했다가 다시 로그인하면 바뀌어요".to_owned(),
        ]
    );
    assert_eq!(marks_of_the_installed_files(), after.marks());
    assert_eq!(apps_of_the_user(), [format!("hanji {version}")]);
    computer.person.comes_back_to_the_window();
    computer.person.types_the_line("echo after-the-update");
    tab.until_it_has_the_line("after-the-update");
    assert_eq!(programs_of_hanji(), programs);
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn the_command_says_that_the_installer_failed_and_the_installed_files_stay() {
    let computer = Computer::with_the_installed("not-by-the-command", &Made::of_this_run());
    let before = what_is_installed();
    let held = held_alone(&installed_folder().join("OpenConsole.exe"));
    let release = release_in(&computer, &Made::of_a_higher_version());

    let ended = update_from(release).output().unwrap();

    drop(held);
    assert_eq!(ended.status.code(), Some(1), "{ended:?}");
    let problem = String::from_utf8(ended.stderr).unwrap();
    assert!(problem.contains(NOT_INSTALLED), "{problem}");
    assert_eq!(what_is_installed(), before);
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn the_installer_goes_on_when_its_command_is_ended() {
    let computer = Computer::with_the_installed("without-its-command", &Made::of_this_run());
    let after = Made::of_a_higher_version();
    let mut command = update_from(release_in(&computer, &after)).spawn().unwrap();
    wait_until("the installer", || {
        !lines_of(INSTALLERS_THAT_RUN).is_empty()
    });

    command.kill().unwrap();
    command.wait().unwrap();

    wait_until("the end of the installer", || {
        lines_of(INSTALLERS_THAT_RUN).is_empty()
    });
    assert_eq!(marks_of_the_installed_files(), after.marks());
}
