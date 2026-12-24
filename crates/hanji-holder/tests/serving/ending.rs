#![cfg(test)]

use std::fs;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use hanji_protocol::answer::Outcome;
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::{Opening, Tab, TabChange};
use rustix::process::{Pid, Signal};

use crate::viewer::{Viewer, command, opening};
use crate::world::{World, is_there, send_signal, wait_until_it_is_gone, write_program};

const LONGEST_END: Duration = Duration::from_secs(8);
const LINES_THAT_IGNORE_EACH_SIGNAL_TO_END: &str = "trap '' HUP INT TERM; echo $$ >> \"$1\"; n=0; while [ $n -lt 1200 ]; do sleep 0.05; n=$((n+1)); done";
const LINES_THAT_TELL_THE_SECRET: &str = "echo $HANJI_AGENT_SECRET > \"$1\"; ";

fn lines_with_a_file(lines: &str, file: &str) -> Opening {
    Opening {
        resume: Some(command(&["/bin/echo", "resumed", "{session}"])),
        ..opening(&["/bin/sh", "-c", lines, "sh", file])
    }
}

pub fn opens_with_a_session(world: &World, lines: &str) -> (Viewer, Tab) {
    let mut viewer = world.viewer();
    let tab = opens_one_more_with_a_session(world, &mut viewer, lines);
    (viewer, tab)
}

fn opens_one_more_with_a_session(world: &World, viewer: &mut Viewer, lines: &str) -> Tab {
    let file = format!("secret-{}", viewer.tabs.len());
    let lines = format!("{LINES_THAT_TELL_THE_SECRET}{lines}");
    let request = viewer.begins_to_open(lines_with_a_file(&lines, &world.path(&file)));
    let tab = viewer.tab_of(request);
    world.agent_reports_the_session(&file, &format!("s{}", viewer.tabs.len()));
    tab
}

fn what_runs_next(world: &World, number: TabNumber) -> String {
    let mut viewer = world.viewer();
    let agent = viewer.tab(number).agent;
    viewer.shows(&[agent]);
    viewer.starts(agent);
    viewer.until_it_ended(agent);
    viewer.ping();
    viewer.picture(agent).text()
}

#[test]
fn programs_that_end_at_the_hang_up_end_with_the_holder() {
    let mut world = World::named("hang-up");
    let mut viewer = world.viewer();
    viewer.opens_lines("exec cat");
    viewer.opens_lines("exec cat");
    let programs = world.programs_that_ran();
    assert_eq!(programs.len(), 2);
    assert_eq!(world.end().code(), Some(0));
    assert!(programs.into_iter().all(|program| !is_there(program)));
}

#[test]
fn a_program_that_ignores_the_hang_up_is_killed_and_the_holder_ends_in_time() {
    let mut world = World::named("ignores");
    let file = world.path("process");
    let mut viewer = world.viewer();
    let request = viewer.begins_to_open(lines_with_a_file(
        LINES_THAT_IGNORE_EACH_SIGNAL_TO_END,
        &file,
    ));
    viewer.tab_of(request);
    world.wait_for_the_file("process", "\n");
    let program = world.programs_that_ran()[0];
    let told = Instant::now();
    assert_eq!(world.end().code(), Some(0));
    assert!(told.elapsed() < LONGEST_END);
    assert!(!is_there(program));
}

#[test]
fn a_name_that_was_not_written_yet_is_written_at_the_end() {
    let mut world = World::named("unwritten");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("printf '\\033]2;fix the login\\007'; exec cat");
    viewer.until("the name", |viewer| {
        viewer.tabs.iter().any(|tab| tab.name == "fix the login")
    });
    world.end();
    world.start();
    assert_eq!(world.viewer().tab(tab.number).name, "fix the login");
}

#[test]
fn an_agent_that_ends_at_the_hang_up_of_the_holder_keeps_its_session() {
    let mut world = World::named("kept-session");
    let (_viewer, tab) =
        opens_with_a_session(&world, "trap 'exit 0' HUP; while :; do sleep 0.05; done");
    world.start_again();
    assert!(what_runs_next(&world, tab.number).contains("resumed s1"));
}

#[test]
fn an_agent_that_ended_shortly_before_the_holder_keeps_its_session() {
    let mut world = World::named("shortly-before");
    let (mut viewer, tab) = opens_with_a_session(&world, "read line; exit 0");
    viewer.types(tab.agent, "\n");
    viewer.until_it_ended(tab.agent);
    world.time_passes(Duration::from_secs(2));
    world.start_again();
    assert!(what_runs_next(&world, tab.number).contains("resumed s1"));
}

#[test]
fn an_agent_that_ended_long_before_the_holder_has_no_session() {
    let mut world = World::named("long-before");
    let (mut viewer, tab) = opens_with_a_session(&world, "read line; exit 0");
    viewer.types(tab.agent, "\n");
    viewer.until_it_ended(tab.agent);
    world.time_passes(Duration::from_secs(10));
    world.start_again();
    let mut viewer = world.viewer();
    viewer.shows(&[tab.agent]);
    assert_eq!(viewer.starts(tab.agent), Outcome::Accepted);
    viewer.ping();
    assert!(!viewer.picture(tab.agent).text().contains("resumed"));
}

#[test]
fn programs_that_end_in_different_ways_after_the_signal_change_no_record() {
    let mut world = World::named("different-ends");
    let mut viewer = world.viewer();
    for end in ["trap 'exit 0' HUP", "trap 'exit 1' HUP", ":"] {
        opens_one_more_with_a_session(
            &world,
            &mut viewer,
            &format!("{end}; while :; do sleep 0.05; done"),
        );
    }
    let first = viewer.tabs[0].number;
    viewer.opens_a_drawer_in(first);
    viewer.changes(TabChange::CloseDrawer { tab: first });
    let kept = |tabs: &[Tab]| {
        tabs.iter()
            .map(|tab| (tab.number, tab.name.clone(), tab.folder.clone()))
            .collect::<Vec<_>>()
    };
    let before = kept(&viewer.tabs);
    world.start_again();
    assert_eq!(kept(&world.viewer().tabs), before);
    for ((number, ..), session) in before.into_iter().zip(["s1", "s2", "s3"]) {
        assert!(what_runs_next(&world, number).contains(&format!("resumed {session}")));
    }
}

#[test]
fn an_agent_that_outlived_its_holder_is_ended_before_a_viewer_is_taken() {
    let mut world = World::named("outlived");
    let file = world.path("process");
    let mut viewer = world.viewer();
    let request = viewer.begins_to_open(lines_with_a_file(
        LINES_THAT_IGNORE_EACH_SIGNAL_TO_END,
        &file,
    ));
    let tab = viewer.tab_of(request);
    world.wait_for_the_file("process", "\n");
    let program = world.programs_that_ran()[0];
    world.kill();
    assert!(is_there(program));
    world.start();
    let mut viewer = world.viewer();
    assert!(!is_there(program));
    assert_eq!(viewer.starts(tab.agent), Outcome::Accepted);
    let running = world.programs_that_ran();
    assert_eq!(
        running.iter().filter(|process| is_there(**process)).count(),
        1
    );
}

#[test]
fn a_program_whose_start_the_system_did_not_tell_within_a_second_runs_on_beside_the_next_holder() {
    let mut world = World::planned("start-not-told");
    world.plan.ps = world.base.join("ps");
    write_program(
        &world.plan.ps,
        &format!(
            "#!/bin/sh\nwhile [ -e {} ]; do /bin/sleep 0.02; done\n/bin/ps \"$@\"\necho told > {}\n",
            world.path("ps-is-silent"),
            world.path("ps-told")
        ),
    );
    fs::write(world.base.join("ps-is-silent"), "").unwrap();
    world.start();
    let file = world.path("process");
    let mut viewer = world.viewer();
    let request = viewer.begins_to_open(lines_with_a_file(
        LINES_THAT_IGNORE_EACH_SIGNAL_TO_END,
        &file,
    ));
    world.wait_for_the_file("process", "\n");
    world.time_passes(Duration::from_secs(1));
    let tab = viewer.tab_of(request);
    world.holds_no_more("ps-is-silent");
    world.wait_for_the_file("ps-told", "\n");
    viewer.changes(TabChange::Name {
        tab: tab.number,
        name: "renamed".to_owned(),
    });
    let program = world.programs_that_ran()[0];
    world.kill();
    world.start();
    world.viewer().ping();
    let records = world.file("held/records.json");
    assert!(!records.contains(&program.to_string()), "{records}");
    assert!(is_there(program));
    send_signal(program, Signal::KILL);
}

#[test]
fn another_program_that_has_the_number_now_runs_on() {
    let mut world = World::named("same-number");
    world.end();
    let mut other = Command::new("/bin/sleep").arg("60").spawn().unwrap();
    let process: i32 = other.id().try_into().unwrap();
    world.adds_to_the_programs_in_the_records(&format!(
        "{{\"process\":{process},\"started\":\"Tue Dec 22 07:25:11 2020\"}}"
    ));
    world.start();
    world.viewer().ping();
    assert_eq!(other.try_wait().unwrap(), None);
    other.kill().unwrap();
    other.wait().unwrap();
}

#[test]
fn the_end_of_a_holder_reaches_the_group_in_the_foreground() {
    let mut world = World::named("foreground");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat");
    let drawer = viewer.opens_a_drawer_in(tab.number);
    let file = world.path("sleeper");
    viewer.types(
        drawer,
        &format!("sh -c 'echo $$ > {file}; exec sleep 60'\n"),
    );
    world.wait_for_the_file("sleeper", "\n");
    let sleeper: i32 = world.file("sleeper").trim().parse().unwrap();
    world.end();
    wait_until_it_is_gone(sleeper);
}

#[test]
fn the_end_of_its_input_ends_the_holder_of_a_test() {
    let world = World::named("input");
    let mut viewer = world.viewer();
    viewer.opens_lines("exec cat");
    let program = world.programs_that_ran()[0];
    let holder = world.holder();
    drop(world);
    assert!(!is_there(holder) && !is_there(program));
}

#[test]
fn a_signal_that_comes_twice_ends_the_holder_once() {
    let mut world = World::named("twice");
    let holder = world.holder();
    assert!(Pid::from_raw(holder).is_some());
    send_signal(holder, Signal::TERM);
    thread::yield_now();
    assert_eq!(world.end().code(), Some(0));
    let ends = world
        .log()
        .into_iter()
        .filter(|line| line.kind == "holder-ended");
    assert_eq!(ends.count(), 1);
}
