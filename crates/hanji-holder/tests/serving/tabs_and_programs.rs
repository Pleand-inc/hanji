#![cfg(test)]

use std::fs;
use std::time::Duration;

use hanji_protocol::answer::Outcome;
use hanji_protocol::deciding_record::record_that_decides;
use hanji_protocol::numbers::{Room, Size, TabNumber, TerminalNumber};
use hanji_protocol::tabs::{Tab, TabChange};
use hanji_protocol::terminal::{End, State, Status};
use hanji_protocol::viewer::Shown;

use crate::viewer::{Viewer, room};
use crate::world::{World, wait_until};

const KILLED: i32 = 9;
const QUESTION: &str = "Do you want to proceed?";
const REPORTS_WORKING: &str = "printf '\\033]7501;state=working\\033\\\\'";
const REPORTS_DONE: &str = "printf '\\033]7501;state=done\\033\\\\'";

fn writes_without_end_to(world: &World, file: &str) -> String {
    let path = world.path(file);
    format!("while :; do echo on >> '{path}'; sleep 0.1; done")
}

fn goes_on_writing(world: &World, files: &[&str]) {
    for file in files {
        let before = world.file(file).len();
        wait_until(file, || world.file(file).len() > before);
    }
}

fn status_of(viewer: &Viewer, terminal: TerminalNumber) -> Option<Status> {
    let records = &viewer.terminals[&terminal].records;
    record_that_decides(records).map(|record| record.status)
}

fn is_named(viewer: &mut Viewer, (tab, name): (TabNumber, &str)) {
    viewer.until(name, |viewer| viewer.tab(tab).name == name);
}

fn gives_a_name(viewer: &mut Viewer, (tab, name): (TabNumber, &str)) {
    let name = name.to_owned();
    let change = TabChange::Name { tab, name };
    assert_eq!(viewer.changes(change), Outcome::Accepted);
}

fn order_names_and_drawers(viewer: &Viewer) -> Vec<Tab> {
    let tabs = viewer.tabs.iter().cloned();
    tabs.map(|tab| Tab {
        last_report_was_seen: false,
        ..tab
    })
    .collect()
}

fn shown_in(room: Room, terminal: TerminalNumber) -> Shown {
    Shown {
        terminal,
        room,
        since: None,
    }
}

#[test]
fn a_drawer_whose_shell_fails_at_its_startup_file_stays_open_with_its_output() {
    for (name, last_line, end) in [
        ("shell-exits", "exit 1", End::Status(1)),
        ("shell-is-killed", "kill -KILL $$", End::Signal(KILLED)),
    ] {
        let world = World::named(name);
        let mut viewer = world.viewer();
        let runs = world.path("runs");
        let tab = viewer.opens_lines(&format!("echo yes > '{runs}'; exec cat"));
        world.wait_for_the_file("runs", "yes");
        let startup = format!("echo bad option\n{last_line}\n");
        fs::write(world.home().join(".zshrc"), startup).unwrap();
        let drawer = viewer.opens_a_drawer_in(tab.number);
        assert_eq!(viewer.until_it_ended(drawer), end);
        viewer.shows(&[tab.agent, drawer]);
        viewer.until_it_shows(drawer, "bad option");
        viewer.ping();
        let after = viewer.tab(tab.number);
        assert_eq!((after.drawer, after.drawer_is_open), (Some(drawer), true));
    }
}

#[test]
fn a_question_in_the_last_of_50_rows_is_in_the_last_of_30_beside_an_open_drawer() {
    let world = World::named("question-in-50");
    let mut viewer = world.viewer();
    let whole = room(80, 50);
    let lines = format!(
        "n=1; while [ $n -lt 50 ]; do echo line $n; n=$((n+1)); done; printf '{QUESTION}'; exec cat"
    );
    let tab = viewer.opens_lines_in(whole, &lines);
    viewer.shows_in(whole, &[tab.agent]);
    viewer.until_it_shows(tab.agent, QUESTION);
    assert_eq!(viewer.picture(tab.agent).rows[49], QUESTION);
    let (above, below) = (room(80, 30), room(80, 20));
    let opens = TabChange::OpenDrawer {
        tab: tab.number,
        room: below,
    };
    assert_eq!(viewer.changes(opens), Outcome::Accepted);
    let drawer = viewer.tab(tab.number).drawer.unwrap();
    let both = [shown_in(above, tab.agent), shown_in(below, drawer)];
    assert_eq!(viewer.asks_to_show(&both), Outcome::Accepted);
    for (terminal, rows) in [(tab.agent, 30), (drawer, 20)] {
        viewer.until_its_size_is(terminal, Size { columns: 80, rows });
    }
    viewer.until("the question in the last row", |viewer| {
        viewer.picture(tab.agent).rows[29] == QUESTION
    });
}

#[test]
fn a_question_on_the_screen_leaves_the_status_that_the_agent_reported() {
    let world = World::named("question-unreported");
    let mut viewer = world.viewer();
    let lines = format!("{REPORTS_WORKING}; read line; echo '{QUESTION}'; exec cat");
    let agent = viewer.opens_lines(&lines).agent;
    viewer.shows(&[agent]);
    viewer.until_it_reports(agent, Status::Working);
    viewer.types(agent, "\n");
    viewer.until_it_shows(agent, QUESTION);
    viewer.ping();
    assert_eq!(status_of(&viewer, agent), Some(Status::Working));
}

#[test]
fn a_program_that_writes_in_english_is_named_and_shown_as_it_writes() {
    let world = World::named("writes-in-english");
    let mut viewer = world.viewer();
    let lines = format!("printf '\\033]2;Fix the login\\007'; echo '{QUESTION}'; exec cat");
    let tab = viewer.opens_lines(&lines);
    viewer.shows(&[tab.agent]);
    is_named(&mut viewer, (tab.number, "Fix the login"));
    viewer.until_it_shows(tab.agent, QUESTION);
    assert_eq!(viewer.picture(tab.agent).rows[0], QUESTION);
}

#[test]
fn a_name_that_one_viewer_gives_is_the_name_in_every_viewer() {
    let world = World::named("named-for-all");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat").number;
    let mut other = world.viewer();
    gives_a_name(&mut viewer, (tab, "결제"));
    for shown in [&mut viewer, &mut other] {
        is_named(shown, (tab, "결제"));
    }
}

#[test]
fn the_tabs_go_on_while_no_viewer_is_attached_for_a_minute() {
    let mut world = World::named("away-for-a-minute");
    let mut viewer = world.viewer();
    let told = world.path("told");
    let of_the_second = format!(
        "{REPORTS_WORKING}; ({}) & while [ ! -e '{told}' ]; do sleep 0.1; done; {REPORTS_DONE}; wait",
        writes_without_end_to(&world, "second")
    );
    let goes_on = |file| format!("{REPORTS_WORKING}; {}", writes_without_end_to(&world, file));
    let agents = [goes_on("first"), of_the_second, goes_on("third")]
        .map(|lines| viewer.opens_lines(&lines))
        .map(|tab| (tab.number, tab.agent));
    let [
        (first, first_agent),
        (_, second_agent),
        (third, third_agent),
    ] = agents;
    for (_, agent) in agents {
        viewer.until_it_reports(agent, Status::Working);
    }
    gives_a_name(&mut viewer, (first, "결제"));
    let to_the_top = TabChange::Move {
        tab: third,
        place_from_1: 1,
    };
    assert_eq!(viewer.changes(to_the_top), Outcome::Accepted);
    let drawer = viewer.opens_a_drawer_in(first);
    let command = format!("{}\n", writes_without_end_to(&world, "drawer"));
    viewer.types(drawer, &command);
    let files = ["first", "second", "third", "drawer"];
    goes_on_writing(&world, &files);
    let tabs_before = order_names_and_drawers(&viewer);
    let programs_before = world.programs_that_ran();
    drop(viewer);
    fs::write(&told, "").unwrap();
    world.time_passes(Duration::from_mins(1));
    goes_on_writing(&world, &files);
    let mut viewer = world.viewer();
    viewer.until_it_reports(second_agent, Status::Done);
    assert_eq!(order_names_and_drawers(&viewer), tabs_before);
    assert!(viewer.tab(first).drawer_is_open);
    for agent in [first_agent, third_agent] {
        assert_eq!(status_of(&viewer, agent), Some(Status::Working));
    }
    for terminal in [first_agent, second_agent, third_agent, drawer] {
        assert_eq!(viewer.state_of(terminal), Some(State::Running));
    }
    assert_eq!(world.programs_that_ran(), programs_before);
}
