#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use hanji_protocol::answer::Outcome;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::tabs::{Opening, Tab, TabChange};
use hanji_protocol::terminal::{End, State, Status};

use crate::viewer::{Viewer, opening};
use crate::world::{World, wait_until, write_program};

const LINES_OF_A_WORKING_AGENT: &str = "printf '\\033]7501;state=working\\033\\\\'; exec cat";

fn folder_in_the_home(world: &World, name: &str) -> PathBuf {
    let folder = world.home().join(name);
    fs::create_dir(&folder).unwrap();
    folder
}

fn opens_in(viewer: &mut Viewer, folder: &str, words: &[&str]) -> Tab {
    let request = viewer.begins_to_open(Opening {
        folder: folder.to_owned(),
        ..opening(words)
    });
    viewer.tab_of(request)
}

fn is_accepted(viewer: &mut Viewer, change: TabChange) {
    assert_eq!(viewer.changes(change), Outcome::Accepted);
}

fn lines_written_in(world: &World, file: &str) -> usize {
    world.file(file).lines().count()
}

fn line(number: usize) -> String {
    format!("line {number}")
}

fn until_it_shows_the_row(viewer: &mut Viewer, terminal: TerminalNumber, row: &str) {
    viewer.until(row, |viewer| {
        viewer
            .pictures
            .get(&terminal)
            .is_some_and(|picture| picture.rows.iter().any(|shown| shown == row))
    });
}

#[test]
fn a_device_gets_its_command_in_a_folder_of_the_home_of_this_computer() {
    let world = World::named("tab-of-a-device");
    let work = folder_in_the_home(&world, "work");
    let programs = folder_in_the_home(&world, "programs");
    for name in ["claude", "codex"] {
        let lines = format!(
            "#!/bin/sh\necho \"{name} in $(pwd -P)\" >> '{}'\nexec cat\n",
            world.path("ran")
        );
        write_program(&programs.join(name), &lines);
    }
    let finds_the_programs = format!("export PATH=\"{}:$PATH\"\n", programs.display());
    fs::write(world.home().join(".zshrc"), finds_the_programs).unwrap();
    opens_in(&mut world.viewer(), "~/", &["claude"]);
    let of_this_computer = format!("claude in {}\n", world.home().display());
    world.wait_for_the_file("ran", &of_this_computer);
    opens_in(&mut world.device(), "~/work", &["codex"]);
    let of_the_device = format!("codex in {}\n", work.display());
    world.wait_for_the_file("ran", &of_the_device);
    assert_eq!(
        world.file("ran"),
        format!("{of_this_computer}{of_the_device}")
    );
}

#[test]
fn a_program_with_the_name_of_wsl_has_no_distribution_on_this_system() {
    let world = World::named("name-of-wsl");
    let program = world.path("wsl.exe");
    write_program(program.as_ref(), "#!/bin/sh\nread line\nexit 3\n");
    let mut viewer = world.viewer();
    let agent = viewer.opens(&[&program, "-d", "dev"]).agent;
    viewer.until("the program", |viewer| {
        let told = viewer.terminals.get(&agent);
        told.is_some_and(|told| told.state == State::Running)
    });
    viewer.types(agent, "\n");
    assert_eq!(viewer.until_it_ended(agent), End::Status(3));
    let names_a_distribution =
        |message: &FromHolder| matches!(message, FromHolder::TerminalInADistribution(_));
    assert!(!viewer.got.iter().any(names_a_distribution));
}

#[test]
fn a_moved_tab_keeps_its_name_its_status_and_its_open_drawer_for_every_viewer() {
    let world = World::named("moved-tab");
    let mut viewer = world.viewer();
    let first = viewer.opens_lines("exec cat").number;
    let working = viewer.opens_lines(LINES_OF_A_WORKING_AGENT);
    viewer.until_it_reports(working.agent, Status::Working);
    let tab = working.number;
    is_accepted(
        &mut viewer,
        TabChange::Name {
            tab,
            name: "로그인".to_owned(),
        },
    );
    let drawer = viewer.opens_a_drawer_in(tab);
    let before = viewer.tab(tab);
    is_accepted(
        &mut viewer,
        TabChange::Move {
            tab,
            place_from_1: 1,
        },
    );
    let other = world.viewer();
    for shown in [&viewer, &other] {
        assert_eq!(shown.tabs[0], before);
        assert_eq!(shown.tabs[1].number, first);
        let told = &shown.terminals[&working.agent];
        assert_eq!(told.state, State::Running);
        assert_eq!(told.records[0].status, Status::Working);
        assert_eq!(shown.state_of(drawer), Some(State::Running));
    }
    assert_eq!(before.name, "로그인");
    assert!(before.drawer_is_open);
}

#[test]
fn a_drawer_starts_in_the_folder_of_the_tab_whose_agent_left_it() {
    let world = World::named("agent-left");
    let work = folder_in_the_home(&world, "work");
    let other = folder_in_the_home(&world, "other");
    let mut viewer = world.viewer();
    let lines = format!(
        "cd ../other && pwd -P > '{}'; exec cat",
        world.path("agent")
    );
    let tab = opens_in(&mut viewer, "~/work", &["/bin/sh", "-c", &lines]);
    world.wait_for_the_file("agent", &format!("{}\n", other.display()));
    let drawer = viewer.opens_a_drawer_in(tab.number);
    viewer.types(drawer, &format!("pwd -P > '{}'\n", world.path("drawer")));
    world.wait_for_the_file("drawer", "\n");
    assert_eq!(world.file("drawer").trim(), work.to_str().unwrap());
}

#[test]
fn a_tab_whose_drawer_was_never_opened_has_no_shell_after_its_agent_and_the_app_started_again() {
    let world = World::named("never-opened");
    let mut viewer = world.viewer();
    let again = world.path("again");
    let lines = format!("if [ -e '{again}' ]; then exec cat; fi; touch '{again}'");
    let tab = viewer.opens_lines(&lines);
    viewer.until_it_ended(tab.agent);
    assert_eq!(viewer.starts(tab.agent), Outcome::Accepted);
    drop(viewer);
    let viewer = world.viewer();
    assert_eq!(viewer.tabs, std::slice::from_ref(&tab));
    assert_eq!(tab.drawer, None);
    assert_eq!(viewer.state_of(tab.agent), Some(State::Running));
    assert_eq!(world.programs_that_ran().len(), 2);
}

#[test]
fn a_command_goes_on_in_a_closed_drawer_and_its_lines_are_there_when_it_opens() {
    let world = World::named("writes-while-closed");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat");
    let drawer = viewer.opens_a_drawer_in(tab.number);
    viewer.shows(&[tab.agent, drawer]);
    let command = format!(
        "n=0; while :; do n=$((n+1)); echo line $n | tee -a '{}'; sleep 1; done\n",
        world.path("written")
    );
    viewer.types(drawer, &command);
    until_it_shows_the_row(&mut viewer, drawer, &line(1));
    is_accepted(&mut viewer, TabChange::CloseDrawer { tab: tab.number });
    viewer.shows(&[tab.agent]);
    let before = lines_written_in(&world, "written");
    wait_until("the lines of 3 seconds", || {
        lines_written_in(&world, "written") >= before + 3
    });
    assert_eq!(viewer.opens_a_drawer_in(tab.number), drawer);
    viewer.pictures.remove(&drawer);
    viewer.shows(&[tab.agent, drawer]);
    until_it_shows_the_row(&mut viewer, drawer, &line(before + 3));
    let rows = viewer.picture(drawer).rows.clone();
    for number in before + 1..before + 3 {
        assert!(rows.contains(&line(number)), "{number} in {rows:?}");
    }
    until_it_shows_the_row(&mut viewer, drawer, &line(before + 5));
}
