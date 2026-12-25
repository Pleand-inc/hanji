#![cfg(test)]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use hanji_protocol::answer::{Outcome, Records};
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::{Opening, TabChange};
use hanji_protocol::terminal::State;
use hanji_protocol::viewer::Prompt;

use crate::commands_of_an_agent::{ASKED, PLACE, opens_with_its_secret_in};
use crate::ending::opens_with_a_session;
use crate::plan::{CLOCK_STANDS_STILL, RECORDS_DO_NOT_RETURN, RECORDS_FIND_NO_ROOM};
use crate::viewer::{Viewer, opening};
use crate::world::{World, wait_until_it_is_gone};

const LONGEST_WAY_TO_THE_DISK: Duration = Duration::from_secs(2);
const RECORDS: &str = "held/records.json";
pub const SECRET: &str = "s3cr3t-7f";
const DAMAGED: &str = "{\"form\":1,\"highest_tab_nu";
const OF_A_LATER_VERSION: &str = "{\"form\":4000000000}";
const OF_A_VERSION_WITHOUT_TEXTS: &str = r#"{
  "form": 1,
  "highest_tab_number": 7,
  "tabs": [
    {
      "number": 7,
      "given_name": "로그인",
      "name_of_its_title": null,
      "folder": "/work/shop",
      "start_command": ["claude"],
      "resume_command": null,
      "session": "s1"
    }
  ],
  "programs": []
}"#;

fn named(tab: TabNumber, name: &str) -> TabChange {
    TabChange::Name {
        tab,
        name: name.to_owned(),
    }
}

fn set_aside_told_to(viewer: &mut Viewer) -> String {
    viewer.ping();
    let [Records::SetAside { file }] = viewer.records.as_slice() else {
        panic!("not told of one file: {:?}", viewer.records);
    };
    file.clone()
}

fn bytes_of(world: &World, file: &str) -> Vec<u8> {
    let path = world.plan.folder.join(file);
    fs::set_permissions(&path, Permissions::from_mode(0o600)).unwrap();
    fs::read(path).unwrap()
}

fn world_with_records(name: &str, text: &str) -> World {
    let mut world = World::planned(name);
    fs::create_dir(&world.plan.folder).unwrap();
    fs::write(world.base.join(RECORDS), text).unwrap();
    world.start();
    world
}

pub fn some_file_holds(folder: &Path, word: &str) -> bool {
    fs::read_dir(folder).unwrap().any(|entry| {
        let entry = entry.unwrap();
        let kind = entry.file_type().unwrap();
        if kind.is_dir() {
            some_file_holds(&entry.path(), word)
        } else {
            kind.is_file()
                && fs::read(entry.path())
                    .unwrap()
                    .windows(word.len())
                    .any(|window| window == word.as_bytes())
        }
    })
}

#[test]
fn a_close_that_was_answered_outlives_the_holder() {
    let mut world = World::named("closed");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat");
    viewer.changes(TabChange::Close {
        tab: tab.number,
        is_confirmed: true,
    });
    world.kill();
    world.start();
    assert_eq!(world.viewer().tabs, []);
}

#[test]
fn a_name_from_a_title_is_on_disk_within_a_second() {
    let mut world = World::named("title-kept");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("read line; printf '\\033]2;fix the login\\007'; exec cat");
    viewer.types(tab.agent, "\n");
    viewer.until("the name", |viewer| {
        viewer.tab(tab.number).name == "fix the login"
    });
    let told = Instant::now();
    world.wait_for_the_file(RECORDS, "\"fix the login\"");
    assert!(told.elapsed() < LONGEST_WAY_TO_THE_DISK);
    world.kill();
    world.start();
    assert_eq!(world.viewer().tab(tab.number).name, "fix the login");
}

#[test]
fn a_session_that_was_reported_outlives_the_holder() {
    let mut world = World::named("session-kept");
    let (_viewer, tab) = opens_with_a_session(&world, "exec cat");
    world.wait_for_the_file(RECORDS, "\"s1\"");
    world.kill();
    world.start();
    let mut viewer = world.viewer();
    viewer.shows(&[tab.agent]);
    assert_eq!(viewer.starts(tab.agent), Outcome::Accepted);
    viewer.until_it_shows(tab.agent, "resumed s1");
}

fn the_texts_outlive_the_holder(name: &str, change: impl FnOnce(&World)) {
    let mut world = World::named(name);
    let mut viewer = world.viewer();
    let tab = opens_with_its_secret_in(&world, &mut viewer, "secret");
    change(&world);
    let told = Instant::now();
    world.wait_for_the_file(RECORDS, "\"fix-login\"");
    assert!(told.elapsed() < LONGEST_WAY_TO_THE_DISK);
    world.kill();
    world.start();
    let later = world.viewer().tab(tab);
    assert_eq!([later.name, later.place], [ASKED, PLACE]);
}

#[test]
fn a_prompt_that_was_reported_outlives_the_holder() {
    the_texts_outlive_the_holder("prompt-kept", |world| {
        let prompt = Prompt {
            text: ASKED.to_owned(),
            folder: Some("/work/fix-login".to_owned()),
        };
        world.agent_reports_the_prompt("secret", prompt);
    });
}

#[test]
fn texts_that_were_told_outlive_the_holder() {
    the_texts_outlive_the_holder("texts-kept", |world| {
        world.agent_tells("secret", (Some(ASKED), Some(PLACE)));
    });
}

#[test]
fn of_a_prompt_nothing_but_the_kept_texts_is_in_a_file() {
    let begins_long = format!("{}{SECRET}\n{SECRET}", "a".repeat(100));
    let command = format!("/login {SECRET}");
    for (name, prompts) in [
        ("command-kept", [command.as_str(), command.as_str()]),
        ("long-kept", [begins_long.as_str(), SECRET]),
    ] {
        let mut world = World::named(name);
        let mut viewer = world.viewer();
        opens_with_its_secret_in(&world, &mut viewer, "secret");
        for text in prompts {
            let prompt = Prompt {
                text: text.to_owned(),
                folder: Some(format!("/work/{SECRET}/shop")),
            };
            world.agent_reports_the_prompt("secret", prompt);
        }
        world.end();
        assert!(some_file_holds(&world.base, "\"shop\""), "{name}");
        assert!(!some_file_holds(&world.base, SECRET), "{name}");
    }
}

#[test]
fn records_of_a_version_without_asked_texts_are_read_with_empty_texts() {
    let world = world_with_records("without-texts", OF_A_VERSION_WITHOUT_TEXTS);
    let mut viewer = world.viewer();
    viewer.ping();
    let [tab] = viewer.tabs.as_slice() else {
        panic!("not one tab: {:?}", viewer.tabs);
    };
    assert_eq!([tab.name.as_str(), &tab.place], ["로그인", ""]);
    assert_eq!(tab.folder, "/work/shop");
    assert_eq!(viewer.records, []);
}

#[test]
fn a_disk_without_room_is_told_until_it_takes_the_records_again() {
    let mut world = World::named("no-room");
    let mut viewer = world.viewer();
    world.holds(RECORDS_FIND_NO_ROOM);
    let tab = viewer.opens_lines("exec cat");
    viewer.shows(&[tab.agent]);
    viewer.types(tab.agent, "it works");
    viewer.until_it_shows(tab.agent, "it works");
    viewer.until("not-saved", |viewer| viewer.records == [Records::NotSaved]);
    drop(viewer);
    let mut later = world.viewer();
    assert_eq!(later.records, [Records::NotSaved]);
    world.holds_no_more(RECORDS_FIND_NO_ROOM);
    world.time_passes(Duration::from_secs(10));
    later.until("saved", |viewer| {
        viewer.records.last() == Some(&Records::Saved)
    });
    world.kill();
    world.start();
    assert_eq!(world.viewer().tabs.len(), 1);
}

#[test]
fn a_write_that_does_not_return_holds_no_answer_back_for_long() {
    let mut world = World::named("no-return");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat");
    world.holds(RECORDS_DO_NOT_RETURN);
    let request = viewer.begins_to_change(named(tab.number, "renamed"));
    world.viewer().ping();
    world.time_passes(Duration::from_secs(1));
    assert_eq!(viewer.outcome_of(request), Outcome::Accepted);
    assert_eq!(viewer.tab(tab.number).name, "renamed");
    viewer.until("not-saved", |viewer| viewer.records == [Records::NotSaved]);
    world.holds_no_more(RECORDS_DO_NOT_RETURN);
    world.time_passes(Duration::from_secs(10));
    viewer.until("saved", |viewer| {
        viewer.records.last() == Some(&Records::Saved)
    });
}

#[test]
fn an_answer_that_waits_for_the_disk_holds_no_screen_back() {
    let mut world = World::named("screen-before-answer");
    let mut viewer = world.viewer();
    let go = world.path("go");
    let tab = viewer.opens_lines(&format!(
        "until [ -e {go} ]; do sleep 0.02; done; echo ready; exec cat"
    ));
    viewer.shows(&[tab.agent]);
    world.holds(CLOCK_STANDS_STILL);
    world.holds(RECORDS_DO_NOT_RETURN);
    let request = viewer.begins_to_change(named(tab.number, "renamed"));
    world.viewer().ping();
    world.time_passes(Duration::from_millis(500));
    world.holds("go");
    viewer.until_it_shows(tab.agent, "ready");
    assert!(!viewer.outcomes.contains_key(&request));
    world.time_passes(Duration::from_millis(500));
    assert_eq!(viewer.outcome_of(request), Outcome::Accepted);
}

#[test]
fn a_disk_and_a_start_that_do_not_answer_hold_up_no_other_terminal_and_no_viewer() {
    let mut world = World::planned("no-hold-up");
    let waits = world.path("shells-wait");
    let startup = format!("while [ -e {waits} ]; do sleep 0.02; done\n");
    fs::write(world.home().join(".zshrc"), startup).unwrap();
    world.start();
    let mut viewer = world.viewer();
    let agent = viewer.opens_lines("exec cat").agent;
    viewer.shows(&[agent]);
    world.holds("shells-wait");
    let mut other = world.viewer();
    let slow = other.begins_to_open(opening(&["/bin/cat"]));
    world.holds(RECORDS_DO_NOT_RETURN);
    other.begins_to_change(named(other.tabs[0].number, "renamed"));
    for number in 0..10 {
        let line = format!("number {number} is read");
        viewer.types(agent, &format!("{line}\n"));
        viewer.until_it_shows(agent, &line);
    }
    other.shows(&[agent]);
    other.until_it_shows(agent, "number 9 is read");
    assert!(other.reads_history(agent, (0, 1)).is_ok());
    assert!(!other.outcomes.contains_key(&slow));
    world.holds_no_more(RECORDS_DO_NOT_RETURN);
    world.holds_no_more("shells-wait");
    other.tab_of(slow);
}

#[test]
fn records_that_cannot_be_understood_are_kept_aside_and_told_to_each_viewer() {
    for (name, text) in [("damaged", DAMAGED), ("later-form", OF_A_LATER_VERSION)] {
        let mut world = world_with_records(name, text);
        let mut viewer = world.viewer();
        assert_eq!(viewer.tabs, []);
        let file = set_aside_told_to(&mut viewer);
        assert_eq!(bytes_of(&world, &file), text.as_bytes());
        world.time_passes(Duration::from_mins(10));
        assert_eq!(set_aside_told_to(&mut world.viewer()), file);
        world.end();
        fs::write(world.base.join(RECORDS), DAMAGED).unwrap();
        world.start();
        let next = set_aside_told_to(&mut world.viewer());
        assert_ne!(next, file);
        assert_eq!(bytes_of(&world, &file), text.as_bytes());
        assert_eq!(bytes_of(&world, &next), DAMAGED.as_bytes());
    }
}

#[test]
fn records_that_may_not_be_read_are_kept_aside_whole() {
    let mut world = World::named("not-readable");
    world.viewer().opens_lines("exec cat");
    world.end();
    let before = world.file(RECORDS);
    let path = world.base.join(RECORDS);
    fs::set_permissions(path, Permissions::from_mode(0o000)).unwrap();
    world.start();
    let mut viewer = world.viewer();
    let file = set_aside_told_to(&mut viewer);
    viewer.opens_lines("exec cat");
    assert_eq!(bytes_of(&world, &file), before.as_bytes());
}

#[test]
fn records_that_can_be_neither_read_nor_renamed_are_not_written_over() {
    let mut world = World::named("not-movable");
    world.viewer().opens_lines("exec cat");
    world.end();
    let before = world.file(RECORDS);
    let path = world.base.join(RECORDS);
    let marked = |mark: &str| {
        let status = Command::new("/usr/bin/chflags")
            .arg(mark)
            .arg(&path)
            .status();
        assert!(status.unwrap().success());
    };
    fs::set_permissions(&path, Permissions::from_mode(0o000)).unwrap();
    marked("uchg");
    world.start();
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat");
    viewer.shows(&[tab.agent]);
    viewer.types(tab.agent, "it works");
    viewer.until_it_shows(tab.agent, "it works");
    viewer.until("not-saved", |viewer| viewer.records == [Records::NotSaved]);
    world.end();
    marked("nouchg");
    assert_eq!(bytes_of(&world, "records.json"), before.as_bytes());
}

#[test]
fn the_next_holder_has_the_tabs_and_runs_none_of_their_programs_until_it_is_asked() {
    let mut world = World::named("restarted");
    let mut viewer = world.viewer();
    for name in ["one", "two", "three"] {
        let folder = world.base.join(name);
        fs::create_dir(&folder).unwrap();
        let request = viewer.begins_to_open(Opening {
            folder: folder.to_str().unwrap().to_owned(),
            ..opening(&["/bin/sh", "-c", "echo \"in $PWD.\"; exec cat"])
        });
        let tab = viewer.tab_of(request);
        viewer.changes(named(tab.number, name));
    }
    let before = viewer.tabs.clone();
    let programs = world.programs_that_ran();
    world.kill();
    programs.iter().copied().for_each(wait_until_it_is_gone);
    world.start();
    let mut viewer = world.viewer();
    let kept = |tabs: &[hanji_protocol::tabs::Tab]| {
        tabs.iter()
            .map(|tab| (tab.number, tab.name.clone(), tab.folder.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(kept(&viewer.tabs), kept(&before));
    let agents = viewer.tabs.iter().map(|tab| tab.agent).collect::<Vec<_>>();
    for agent in &agents {
        assert_eq!(viewer.state_of(*agent), Some(State::NotStarted));
        let parts = viewer.reads_history(*agent, (0, 1_000)).unwrap();
        assert!(parts.iter().all(|part| part.rows.is_empty()));
    }
    assert_eq!(world.programs_that_ran(), programs);
    viewer.shows(&[agents[1]]);
    assert_eq!(viewer.starts(agents[1]), Outcome::Accepted);
    viewer.until_it_shows(agents[1], "/two.");
}

#[test]
fn what_a_terminal_showed_is_in_no_file() {
    let mut world = World::named("no-trace");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat");
    viewer.shows(&[tab.agent]);
    for _ in 0..40 {
        viewer.types(tab.agent, &format!("{SECRET}\n"));
    }
    viewer.until_it_shows(tab.agent, SECRET);
    viewer.changes(named(tab.number, "renamed"));
    world.kill();
    assert!(!some_file_holds(&world.base, SECRET));
    assert!(some_file_holds(&world.base, "renamed"));
}
