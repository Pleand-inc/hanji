#![cfg(test)]

use std::time::{Duration, Instant};

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::screen::MouseReports;
use hanji_protocol::tabs::{Opening, TabChange};
use hanji_protocol::terminal::{End, State, Status};
use rustix::process::Signal;

use crate::viewer::{Viewer, command, opening};
use crate::world::{World, is_there, send_signal, wait_until};

const KILLED: i32 = 9;

fn working_records_at_the_end(viewer: &Viewer, terminal: TerminalNumber) -> usize {
    viewer
        .got
        .iter()
        .filter_map(|message| {
            if let FromHolder::Terminal(told) = message {
                Some(told)
            } else {
                None
            }
        })
        .filter(|told| told.number == terminal && matches!(told.state, State::Ended(_)))
        .flat_map(|told| &told.records)
        .filter(|record| record.status == Status::Working)
        .count()
}

#[test]
fn a_program_that_prints_and_ends_at_once_leaves_its_last_line() {
    let world = World::named("hello");
    let mut viewer = world.viewer();
    for _ in 0..100 {
        let tab = viewer.opens(&["/bin/echo", "hello"]);
        assert_eq!(viewer.until_it_ended(tab.agent), End::Status(0));
        viewer.shows(&[tab.agent]);
        viewer.until_it_shows(tab.agent, "hello");
        viewer.changes(TabChange::Close {
            tab: tab.number,
            is_confirmed: true,
        });
    }
}

#[test]
fn every_viewer_is_told_the_status_or_the_signal_of_an_end() {
    let world = World::named("statuses");
    let mut viewer = world.viewer();
    let mut other = world.viewer();
    let with_a_status = viewer.opens_lines("exit 3").agent;
    let killed = viewer.opens_lines("exec cat").agent;
    send_signal(world.programs_that_ran()[1], Signal::KILL);
    for viewer in [&mut viewer, &mut other] {
        assert_eq!(viewer.until_it_ended(with_a_status), End::Status(3));
        assert_eq!(viewer.until_it_ended(killed), End::Signal(KILLED));
    }
}

#[test]
fn a_program_in_the_background_holds_back_no_end() {
    let world = World::named("background");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines(
        "trap '' HUP; (while echo later; do sleep 0.01; done) & read line; echo last; exit 0",
    );
    viewer.shows(&[tab.agent]);
    viewer.until_it_shows(tab.agent, "later");
    assert_eq!(world.terminals_that_it_holds(), 1);
    let told = Instant::now();
    viewer.types(tab.agent, "\n");
    assert_eq!(viewer.until_it_ended(tab.agent), End::Status(0));
    assert!(told.elapsed() < Duration::from_secs(1));
    assert_eq!(world.terminals_that_it_holds(), 0);
    viewer.ping();
    let at_the_end = viewer.picture(tab.agent).clone();
    std::thread::sleep(Duration::from_millis(100));
    viewer.ping();
    assert_eq!(viewer.picture(tab.agent), &at_the_end);
}

#[test]
fn an_agent_that_is_killed_at_work_neither_works_nor_wants_the_mouse() {
    let world = World::named("killed-at-work");
    let mut viewer = world.viewer();
    let agent = viewer
        .opens_lines("printf '\\033[?1003h\\033]7501;state=working\\033\\\\motion'; exec cat")
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "motion");
    viewer.until_it_reports(agent, Status::Working);
    assert_eq!(viewer.picture(agent).modes.mouse, MouseReports::AllMotion);
    send_signal(world.programs_that_ran()[0], Signal::KILL);
    viewer.until_it_ended(agent);
    viewer.until("the modes of an ended program", |viewer| {
        viewer.picture(agent).modes.mouse == MouseReports::None
    });
    assert_eq!(working_records_at_the_end(&viewer, agent), 0);
}

#[test]
fn a_report_that_is_the_last_output_ends_with_its_program() {
    let world = World::named("last-report");
    let mut viewer = world.viewer();
    for _ in 0..20 {
        let agent = viewer
            .opens(&["/usr/bin/printf", "\\033]7501;state=working\\033\\\\"])
            .agent;
        viewer.until_it_ended(agent);
        assert_eq!(working_records_at_the_end(&viewer, agent), 0);
    }
}

#[test]
fn an_ended_terminal_shows_its_error_to_a_viewer_that_comes_later() {
    let world = World::named("error");
    let mut first = world.viewer();
    let agent = first
        .opens_lines(
            "i=0; while [ $i -lt 40 ]; do echo $i; i=$((i+1)); done; echo an error; exit 1",
        )
        .agent;
    first.until_it_ended(agent);
    let mut viewer = world.viewer();
    assert_eq!(viewer.state_of(agent), Some(State::Ended(End::Status(1))));
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "an error");
    let parts = viewer.reads_history(agent, (0, 3)).unwrap();
    let rows = parts
        .iter()
        .flat_map(|part| &part.rows)
        .map(crate::viewer::text_of)
        .collect::<Vec<_>>();
    assert_eq!(rows, ["0", "1", "2"]);
    assert_eq!(world.terminals_that_it_holds(), 0);
}

#[test]
fn a_terminal_that_is_started_again_begins_empty_in_the_same_folder() {
    let world = World::named("again");
    let mut viewer = world.viewer();
    let file = world.path("secret");
    let lines = format!(
        "echo $HANJI_AGENT_SECRET > {file}
         i=0; while [ $i -lt 40 ]; do echo before; i=$((i+1)); done
         read line; exit 1"
    );
    let request = viewer.begins_to_open(Opening {
        resume: Some(command(&[
            "/bin/sh",
            "-c",
            "echo \"resumed $1 in $PWD.\"; exec cat",
            "sh",
            "{session}",
        ])),
        ..opening(&["/bin/sh", "-c", &lines])
    });
    let tab = viewer.tab_of(request);
    world.agent_reports_the_session("secret", "s1");
    viewer.types(tab.agent, "\n");
    assert_eq!(viewer.until_it_ended(tab.agent), End::Status(1));
    viewer.shows(&[tab.agent]);
    assert_eq!(viewer.starts(tab.agent), Outcome::Accepted);
    assert_eq!(viewer.state_of(tab.agent), Some(State::Running));
    viewer.until_it_shows(tab.agent, "resumed s1 in /usr/share.");
    let picture = viewer.picture(tab.agent);
    assert!(!picture.text().contains("before"));
    assert_eq!(picture.first_row(), 0);
}

#[test]
fn a_closed_terminal_is_gone_for_every_viewer_before_its_program_has_ended() {
    let world = World::named("gone");
    let mut viewer = world.viewer();
    let mut other = world.viewer();
    let tab = viewer.opens_lines("trap '' HUP; echo ready; while :; do sleep 0.02; done");
    viewer.shows(&[tab.agent]);
    viewer.until_it_shows(tab.agent, "ready");
    other.until("the tab", |viewer| viewer.tabs.len() == 1);
    let program = world.programs_that_ran()[0];
    assert_eq!(
        viewer.changes(TabChange::Close {
            tab: tab.number,
            is_confirmed: true
        }),
        Outcome::Accepted
    );
    other.until("a list without the tab", |viewer| viewer.tabs.is_empty());
    assert_eq!(viewer.tabs, []);
    assert_eq!(
        other.starts(tab.agent),
        Outcome::Refused(Refusal::TerminalUnknown)
    );
    assert!(is_there(program));
}

#[test]
fn a_program_that_left_its_terminal_runs_on_after_the_close() {
    let world = World::named("detached");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat");
    let drawer = viewer.opens_a_drawer_in(tab.number);
    let shell = world.programs_that_ran()[1];
    let file = world.path("server");
    viewer.types(
        drawer,
        &format!("nohup sh -c 'echo $$ > {file}; exec sleep 60' > /dev/null 2>&1 &!\n"),
    );
    world.wait_for_the_file("server", "\n");
    let server: i32 = world.file("server").trim().parse().unwrap();
    viewer.changes(TabChange::Close {
        tab: tab.number,
        is_confirmed: true,
    });
    wait_until("the end of the shell", || !is_there(shell));
    assert!(is_there(server));
    send_signal(server, Signal::KILL);
}
