#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use hanji_app::holder::installation::Installation;
use hanji_protocol::tabs::{Command, TabChange};
use hanji_system::User;

use crate::holder_of_a_test::HolderOfATest;
use crate::typing::changes;
use crate::world::{World, tabs};

pub const SWITCHED_OFF: &str =
    "hanji가 꺼져 있어요. 시스템 설정의 로그인 항목에서 hanji를 켜 주세요";
const SETTINGS_OF_CLAUDE_CODE: [(&str, &str); 3] = [
    (".claude.json", "{\"numStartups\": 3}\n"),
    (".claude/settings.json", "{\n  \"hooks\": {}\n}"),
    (".claude/settings.local.json", "{\"permissions\":{}}"),
];

fn started_by(launchctl: &str) -> World {
    let mut world = World::unattached(HolderOfATest::with(tabs(1)), "");
    world.use_the_launchctl(launchctl);
    world
}

fn in_the_folder_of_the_holder(world: &World, name: &str) -> Option<String> {
    fs::read_to_string(world.folder.join("h").join(name)).ok()
}

#[test]
fn a_holder_that_does_not_run_is_started_by_launchd_from_the_folder_of_hanji() {
    let mut world = started_by("exit 0");
    world.put_the_program("hanji-enclave");
    world.show_the_window();
    world.wait_for_another_program(|world| !world.asked_of_launchctl().is_empty());
    let list = world
        .folder
        .join("jobs/kr.co.salesmaker.hanji.holder.plist");
    let asked = format!("bootstrap gui/501 {}", list.display());
    assert_eq!(world.asked_of_launchctl(), [asked]);
    let program = world.folder.join("h/hanji-holder");
    let named = format!("<string>{}</string>", program.display());
    assert!(fs::read_to_string(list).unwrap().contains(&named));
    for name in ["hanji-holder", "hanji-enclave"] {
        let copied = in_the_folder_of_the_holder(&world, name);
        assert_eq!(copied.as_deref(), Some(name));
    }
}

fn write_the_settings_of_claude_code(home: &Path) {
    fs::create_dir(home.join(".claude")).unwrap();
    for (name, text) in SETTINGS_OF_CLAUDE_CODE {
        fs::write(home.join(name), text).unwrap();
    }
}

fn files_of_claude_code(home: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let beside = fs::read_dir(home).unwrap();
    let inside = fs::read_dir(home.join(".claude")).unwrap();
    beside
        .chain(inside)
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file() && path.to_string_lossy().contains("/.claude"))
        .map(|path| (path.clone(), fs::read(path).unwrap()))
        .collect()
}

fn opened_with(world: &World) -> Option<&Command> {
    changes(world).into_iter().find_map(|change| {
        if let TabChange::Open(opening) = change {
            Some(&opening.start)
        } else {
            None
        }
    })
}

#[test]
fn an_installation_a_start_and_a_new_tab_leave_the_settings_of_claude_code() {
    let mut world = World::unattached_as_shipped(HolderOfATest::with(Vec::new()));
    let home = world.folder.clone();
    write_the_settings_of_claude_code(&home);
    let before = files_of_claude_code(&home);
    assert_eq!(before.len(), SETTINGS_OF_CLAUDE_CODE.len());
    world.use_the_launchctl("exit 0");
    world.show_the_window();
    world.wait_for_another_program(|world| !world.asked_of_launchctl().is_empty());
    world.begin_the_holder();
    world.wait_for_another_program(|world| opened_with(world).is_some());
    let start = opened_with(&world).unwrap();
    assert_eq!(start.program, "claude");
    assert_eq!(start.arguments[0], "--settings");
    assert_eq!(files_of_claude_code(&home), before);
}

#[test]
fn a_session_is_reported_through_the_copy_of_the_holder_that_outlives_the_bundle() {
    let programs = PathBuf::from("/Applications/hanji.app/Contents/MacOS");
    let user = User::numbered(501);
    let in_the_home = Installation::in_the_home(Path::new("/Users/o'hara"), (programs, user));
    assert_eq!(
        in_the_home.command_that_reports_a_session(),
        r"'/Users/o'\''hara/Library/Application Support/hanji/hanji-holder' report"
    );
}

#[test]
fn a_session_goes_to_the_holder_of_the_folder_that_was_named() {
    let in_a_folder = Installation::in_a_folder("/tmp/a trial".into(), "/built".into());
    assert_eq!(
        in_a_folder.command_that_reports_a_session(),
        "'/built/hanji-holder' report --folder '/tmp/a trial'"
    );
}

#[test]
fn a_missing_program_of_the_enclave_does_not_hold_the_holder_back() {
    let mut world = started_by("exit 0");
    world.show_the_window();
    world.wait_for_another_program(|world| !world.asked_of_launchctl().is_empty());
    assert_eq!(in_the_folder_of_the_holder(&world, "hanji-enclave"), None);
    assert!(in_the_folder_of_the_holder(&world, "hanji-holder").is_some());
}

#[test]
fn a_job_that_is_loaded_is_started() {
    let mut world = started_by("[ \"$1\" = kickstart ]");
    world.show_the_window();
    world.wait_for_another_program(|world| world.asked_of_launchctl().len() == 2);
    let started = "kickstart gui/501/kr.co.salesmaker.hanji.holder";
    assert_eq!(world.asked_of_launchctl()[1], started);
}

#[test]
fn a_job_that_is_switched_off_is_told_in_the_window() {
    let mut world = started_by("exit 119");
    world.show_the_window();
    world.wait_for_another_program(|world| {
        world
            .last_elements()
            .iter()
            .any(|label| label == SWITCHED_OFF)
    });
    world.begin_the_holder();
    world.wait(10_000);
    let asked = world.asked_of_launchctl();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].starts_with("bootstrap "));
    assert_eq!(world.holder.count_of_the_attached, 0);
}
