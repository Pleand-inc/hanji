#![cfg(test)]

use std::fs::{self, Permissions};
use std::os::fd::OwnedFd;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::process::{Child, Command};
use std::time::Duration;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::tabs::Opening;
use hanji_protocol::terminal::{End, State};
use hanji_protocol::viewer::Shown;
use rustix::process::Signal;

use crate::disk::some_file_holds;
use crate::newer::{a_new_version_takes_over, counted_without_a_gap, lines_that_count};
use crate::viewer::{NO_SCREEN, ROOM, Viewer, opening};
use crate::world::{World, is_there, send_signal, write_program};

const WAIT_OF_THE_LAST_VIEWER: Duration = Duration::from_mins(1);
const TITLE: &str = "title-of-the-quick-shell";
const VARIABLES_OF_AN_AGENT: [&str; 2] = ["HANJI_AGENT_SECRET", "HANJI_HOLDER"];

fn programs_that_ran_before_a_tab(world: &World) -> Vec<i32> {
    world.viewer().opens_lines("exec cat");
    let mut programs = world.programs_that_ran();
    programs.pop();
    programs
}

fn opens_it_and_prints(viewer: &mut Viewer, text: &str) -> TerminalNumber {
    let quick = viewer.opens_the_quick_terminal();
    viewer.shows(&[quick]);
    let (begin, end) = text.split_at(1);
    viewer.types(quick, &format!("echo {begin}''{end}\n"));
    viewer.until_it_shows(quick, text);
    quick
}

fn opens_and_shows(viewer: &mut Viewer) -> TerminalNumber {
    let quick = viewer.opens_the_quick_terminal();
    viewer.shows(&[quick]);
    quick
}

#[test]
fn the_first_request_starts_the_login_shell_in_the_home_folder_in_the_room_of_the_viewer() {
    let world = World::named("quick-first");
    let mut viewer = world.viewer();
    let quick = viewer.opens_the_quick_terminal();
    assert_eq!(viewer.state_of(quick), Some(State::Running));
    let told = world.path("told");
    let line = format!("[[ -o login ]] && echo $ZSH_NAME $(stty size) $(pwd -P) > '{told}'\n");
    viewer.types(quick, &line);
    world.wait_for_the_file("told", "\n");
    let expected = format!("zsh 24 80 {}\n", world.home().display());
    assert_eq!(world.file("told"), expected);
    assert_eq!(viewer.tabs, []);
}

#[test]
fn a_second_request_gets_the_terminal_with_its_screen_and_starts_nothing() {
    let world = World::named("quick-second");
    let quick = opens_it_and_prints(&mut world.viewer(), "kept");
    let mut second = world.viewer();
    assert_eq!(opens_and_shows(&mut second), quick);
    second.until_it_shows(quick, "kept");
    assert_eq!(programs_that_ran_before_a_tab(&world).len(), 1);
}

fn states_told(viewer: &Viewer) -> Vec<State> {
    let told = viewer.got.iter().filter_map(|message| {
        if let FromHolder::Terminal(terminal) = message {
            Some(terminal.state)
        } else {
            None
        }
    });
    let mut states: Vec<State> = told.collect();
    states.dedup();
    states
}

#[test]
fn a_viewer_is_told_a_start_that_it_asked_for_and_none_of_a_shell_that_ran_before() {
    let world = World::named("quick-start-told");
    let mut first = world.viewer();
    first.opens_the_quick_terminal();
    assert_eq!(states_told(&first), [State::Starting, State::Running]);

    let mut later = world.viewer();
    let quick = later.opens_the_quick_terminal();
    assert_eq!(states_told(&later), [State::Running]);

    later.types(quick, "exit\n");
    let end = later.until_it_ended(quick);
    later.forgets();
    later.opens_the_quick_terminal();
    assert_eq!(end, End::Status(0));
    assert_eq!(states_told(&later), [State::Starting, State::Running]);
}

#[test]
fn two_requests_at_one_moment_get_one_shell() {
    let world = World::named("quick-at-once");
    fs::write(world.home().join(".zshrc"), "sleep 3; PS1='> '\n").unwrap();
    let mut viewers = [world.viewer(), world.viewer()];
    let requests = viewers
        .each_mut()
        .map(Viewer::begins_to_open_the_quick_terminal);
    let [first, second] = [0, 1].map(|asker| viewers[asker].outcome_of(requests[asker]));
    assert!(
        matches!(first, Outcome::AcceptedWithTerminal(_)),
        "{first:?}"
    );
    assert_eq!(first, second);
    assert_eq!(programs_that_ran_before_a_tab(&world).len(), 1);
}

#[test]
fn a_request_after_the_shell_ended_starts_another_on_an_empty_screen() {
    let world = World::named("quick-ended");
    let mut viewer = world.viewer();
    let quick = opens_it_and_prints(&mut viewer, "before");
    viewer.types(quick, "exit\n");
    viewer.until_it_ended(quick);

    let mut other = world.viewer();
    let again = opens_and_shows(&mut other);

    other.until_it_shows(again, ">");
    let picture = other.picture(again);
    assert!(!picture.text().contains("before"), "{picture:?}");
    assert_eq!(picture.first_row(), 0);
    assert_eq!(other.state_of(again), Some(State::Running));
    let programs = programs_that_ran_before_a_tab(&world);
    assert_eq!(programs.len(), 2);
    assert!(is_there(programs[1]));
}

fn viewer_in_a_process_of_its_own(world: &World) -> (Child, Viewer) {
    let (here, there) = UnixStream::pair().unwrap();
    let process = Command::new("/usr/bin/nc")
        .arg("-U")
        .arg(world.socket())
        .stdin(OwnedFd::from(there.try_clone().unwrap()))
        .stdout(OwnedFd::from(there))
        .spawn()
        .unwrap();
    (process, Viewer::attached_over(here))
}

fn is_there_a_minute_later(world: &mut World, quick: TerminalNumber) {
    world.time_passes(WAIT_OF_THE_LAST_VIEWER);
    let mut later = world.viewer();
    assert_eq!(opens_and_shows(&mut later), quick);
    later.until_it_shows(quick, "kept");
    let programs = programs_that_ran_before_a_tab(world);
    assert_eq!(programs.len(), 1);
    assert!(is_there(programs[0]));
}

#[test]
fn the_shell_runs_on_after_its_last_viewer_closed_its_connection() {
    let mut world = World::named("quick-closed");
    let quick = opens_it_and_prints(&mut world.viewer(), "kept");
    is_there_a_minute_later(&mut world, quick);
}

#[test]
fn the_shell_runs_on_after_its_last_viewer_was_killed() {
    let mut world = World::named("quick-killed");
    let (mut process, mut viewer) = viewer_in_a_process_of_its_own(&world);
    let quick = opens_it_and_prints(&mut viewer, "kept");
    process.kill().unwrap();
    process.wait().unwrap();
    is_there_a_minute_later(&mut world, quick);
}

#[test]
fn a_home_folder_that_may_not_be_entered_refuses_the_quick_shell_until_it_may() {
    let world = World::named("quick-no-home");
    let mut viewer = world.viewer();
    let may = |mode| fs::set_permissions(world.home(), Permissions::from_mode(mode)).unwrap();
    may(0o000);
    let refused = viewer.asks_for_the_quick_terminal();
    may(0o700);
    assert_eq!(
        refused,
        Outcome::Refused(Refusal::FolderMissing {
            folder: "~/".to_owned()
        })
    );
    viewer.ping();
    assert_eq!(states_told(&viewer), [State::Starting]);
    assert_eq!(world.terminals_that_it_holds(), 0);
    opens_it_and_prints(&mut viewer, "runs");
}

#[test]
fn the_quick_shell_has_the_environment_of_a_drawer_shell() {
    let world = World::named("quick-environment");
    let mut viewer = world.viewer();
    let request = viewer.begins_to_open(Opening {
        folder: "~/".to_owned(),
        ..opening(&["/bin/cat"])
    });
    let tab = viewer.tab_of(request).number;
    let drawer = viewer.opens_a_drawer_in(tab);
    let quick = viewer.opens_the_quick_terminal();
    let environment_in = |(viewer, terminal): (&mut Viewer, TerminalNumber), file: &str| {
        let path = world.path(file);
        let line = format!("env | sort > '{path}'; echo all > '{path}.whole'\n");
        viewer.types(terminal, &line);
        world.wait_for_the_file(&format!("{file}.whole"), "all");
        world.file(file)
    };
    let of_the_drawer = environment_in((&mut viewer, drawer), "drawer");
    let of_the_quick_shell = environment_in((&mut viewer, quick), "quick");
    assert!(of_the_quick_shell.contains("PATH="));
    assert_eq!(of_the_quick_shell, of_the_drawer);
    for variable in VARIABLES_OF_AN_AGENT {
        assert!(!of_the_quick_shell.contains(variable), "{variable}");
    }
}

#[test]
fn the_title_the_bell_and_the_end_are_told_to_the_viewer_that_asked_alone() {
    let world = World::named("quick-told");
    let mut other = world.viewer();
    let mut asker = world.viewer();
    let quick = asker.opens_the_quick_terminal();
    other.forgets();
    asker.forgets();
    let line = format!("printf '\\033]2;{TITLE}\\007\\007'; exit 3\n");
    asker.types(quick, &line);
    assert_eq!(asker.until_it_ended(quick), End::Status(3));
    let title = asker.terminals[&quick].title.as_deref();
    assert_eq!(title, Some(TITLE));
    let rang = |message: &FromHolder| matches!(message, FromHolder::Bell(rung) if *rung == quick);
    assert!(asker.got.iter().any(rang));
    other.ping();
    let is_an_answer = |message: &FromHolder| matches!(message, FromHolder::Answer(_));
    assert!(other.got.iter().all(is_an_answer), "{:?}", other.got);
}

#[test]
fn a_viewer_that_did_not_ask_reaches_the_quick_shell_with_no_message() {
    let world = World::named("quick-hidden");
    let mut asker = world.viewer();
    let quick = opens_it_and_prints(&mut asker, "kept");
    let mut other = world.viewer();
    let unknown = Outcome::Refused(Refusal::TerminalUnknown);
    let shown = Shown {
        terminal: quick,
        room: ROOM,
        since: None,
    };
    assert_eq!(other.asks_to_show(&[shown]), unknown);
    assert_eq!(other.starts(quick), unknown);
    assert_eq!(
        other.reads_history(quick, (0, 1)),
        Err(Refusal::TerminalUnknown)
    );
    other.types(quick, "echo reached\n");
    other.until("the refusal of the input", |viewer| {
        !viewer.input_refusals.is_empty()
    });
    asker.types(quick, "echo la''st\n");
    asker.until_it_shows(quick, "last");
    assert!(!asker.picture(quick).text().contains("reached"));
    assert_eq!(other.screens_of(quick), NO_SCREEN);
}

#[test]
fn the_list_of_the_tabs_holds_a_new_tab_alone_beside_the_quick_shell() {
    let world = World::named("quick-in-no-list");
    let mut asker = world.viewer();
    let mut other = world.viewer();
    asker.opens_the_quick_terminal();
    let tab = other.opens_lines("exec cat");
    asker.until("the new tab", |viewer| !viewer.tabs.is_empty());
    assert_eq!(asker.tabs, std::slice::from_ref(&tab));
    assert_eq!(other.tabs, [tab]);
}

#[test]
fn a_viewer_that_attaches_is_told_of_the_terminal_of_the_tab_alone() {
    let world = World::named("quick-attached");
    let mut asker = world.viewer();
    let tab = asker.opens_lines("exec cat");
    asker.opens_the_quick_terminal();
    let viewer = world.viewer();
    let [
        FromHolder::FirstAnswer(_),
        FromHolder::Tabs(tabs),
        FromHolder::Terminal(terminal),
        FromHolder::Answer(_),
    ] = viewer.got.as_slice()
    else {
        panic!("{:?}", viewer.got);
    };
    assert_eq!(terminal.number, tab.agent);
    assert_eq!(*tabs, [tab]);
}

#[test]
fn a_new_version_goes_on_with_the_quick_shell_and_loses_nothing_of_its_output() {
    let world = World::named("quick-handed-on");
    let mut viewer = world.viewer();
    let quick = opens_and_shows(&mut viewer);
    let counts = world.base.join("counts");
    write_program(
        &counts,
        &format!("#!/bin/sh\n{}\n", lines_that_count(&world)),
    );
    viewer.types(quick, &format!("exec '{}'\n", counts.display()));
    viewer.until_it_shows(quick, "count 9");
    a_new_version_takes_over(&world);
    let mut later = world.viewer();
    assert!(later.terminals.is_empty());
    assert_eq!(opens_and_shows(&mut later), quick);
    counted_without_a_gap(&world, &mut later, quick);
    assert_eq!(programs_that_ran_before_a_tab(&world).len(), 1);
}

#[test]
fn a_new_version_starts_another_quick_shell_after_the_one_that_ended_before_it() {
    let world = World::named("quick-ended-before");
    let mut viewer = world.viewer();
    let quick = viewer.opens_the_quick_terminal();
    viewer.types(quick, "exit\n");
    viewer.until_it_ended(quick);
    a_new_version_takes_over(&world);
    opens_it_and_prints(&mut world.viewer(), "runs");
    assert_eq!(programs_that_ran_before_a_tab(&world).len(), 2);
}

fn is_not_there_after(name: &str, ends: impl FnOnce(&mut World)) {
    let mut world = World::named(name);
    let mut viewer = world.viewer();
    let quick = viewer.opens_the_quick_terminal();
    viewer.types(quick, &format!("printf '\\033]2;{TITLE}\\007'\n"));
    viewer.until("the title", |viewer| {
        viewer.terminals[&quick].title.as_deref() == Some(TITLE)
    });
    let tab = viewer.opens_lines("exec cat");
    let programs = world.programs_that_ran();
    let records = world.file("held/records.json");
    let names = |process: i32| records.contains(&format!("\"process\": {process},"));
    assert!(!names(programs[0]), "{records}");
    assert!(names(programs[1]), "{records}");

    ends(&mut world);

    let mut viewer = world.viewer();
    let left = viewer.tabs.iter().map(|tab| tab.number);
    assert_eq!(left.collect::<Vec<_>>(), [tab.number]);
    let told = viewer.terminals.keys().copied();
    assert_eq!(told.collect::<Vec<_>>(), [viewer.tab(tab.number).agent]);
    assert!(!some_file_holds(&world.plan.folder, TITLE));
    assert_eq!(programs_that_ran_before_a_tab(&world), programs);
    opens_it_and_prints(&mut viewer, "runs");
}

#[test]
fn a_holder_that_the_system_ended_leaves_no_quick_shell_to_the_next() {
    is_not_there_after("quick-restarted", World::start_again);
}

#[test]
fn a_holder_that_was_killed_leaves_no_quick_shell_to_the_next() {
    is_not_there_after("quick-holder-killed", |world| {
        world.kill();
        world.start();
    });
}

#[test]
fn a_quick_shell_that_ignores_the_hang_up_runs_on_beside_the_next_holder_and_its_own() {
    let mut world = World::named("quick-ignores");
    let mut viewer = world.viewer();
    let quick = viewer.opens_the_quick_terminal();
    let ignores = world.path("ignores");
    let line = format!("trap '' HUP; echo so > '{ignores}'; while :; do sleep 0.05; done\n");
    viewer.types(quick, &line);
    world.wait_for_the_file("ignores", "so");
    let of_before = *programs_that_ran_before_a_tab(&world).last().unwrap();
    world.kill();
    world.start();
    opens_it_and_prints(&mut world.viewer(), "runs");
    let present = *programs_that_ran_before_a_tab(&world).last().unwrap();
    assert_ne!(of_before, present);
    assert!(is_there(of_before) && is_there(present));
    send_signal(of_before, Signal::KILL);
}
