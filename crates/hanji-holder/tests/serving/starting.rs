#![cfg(test)]

use std::fs;
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::thread;
use std::time::Duration;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::RequestNumber;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::tabs::{Opening, TabChange};
use hanji_protocol::terminal::{End, State};

use crate::acts::is_closed;
use crate::newer::rows_of_all;
use crate::viewer::{Viewer, first_message, opening};
use crate::world::{PATIENCE, World, is_there, wait_until, wait_until_it_is_gone, write_program};

const GO: &str = "go";
const LONGER_THAN_A_FIRST_MESSAGE_MAY_TAKE: Duration = Duration::from_secs(11);
const FAULTY_ACT: [u8; 4] = [0xFF; 4];

fn world_whose_shell_waits(name: &str) -> World {
    let world = World::planned(name);
    let wait = format!(
        "echo $$ >> {}\nuntil [ -e {} ]; do sleep 0.02; done\n",
        world.path("shells"),
        world.path(GO)
    );
    fs::write(world.home().join(".zshrc"), wait).unwrap();
    world
}

fn missing(program: &str) -> Outcome {
    Outcome::Refused(Refusal::CommandMissing {
        program: program.to_owned(),
    })
}

fn not_started_agent(world: &mut World, words: &[&str]) -> hanji_protocol::numbers::TerminalNumber {
    world.holds(GO);
    let agent = world.viewer().opens(words).agent;
    world.start_again();
    world.holds_no_more(GO);
    agent
}

fn names_another_tab_meanwhile(
    viewer: &mut Viewer,
    slow: RequestNumber,
    tab: hanji_protocol::numbers::TabNumber,
) {
    assert_eq!(
        viewer.changes(TabChange::Name {
            tab,
            name: "renamed".to_owned()
        }),
        Outcome::Accepted
    );
    assert!(!viewer.outcomes.contains_key(&slow));
}

#[test]
fn a_question_of_a_startup_file_is_answered_by_the_person_in_a_drawer() {
    let mut world = World::planned("question");
    let zshrc = "PS1='> '\nif [ -t 0 ] && [ -z \"$ASKED\" ] && [ -e ~/ask ]; then\n\
                 echo which one; read answer; echo \"got $answer.\"\nfi\n";
    fs::write(world.home().join(".zshrc"), zshrc).unwrap();
    world.start();
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat").number;
    fs::write(world.home().join("ask"), "").unwrap();
    let drawer = viewer.opens_a_drawer_in(tab);
    viewer.shows(&[drawer]);
    viewer.until_it_shows(drawer, "which one");
    world.time_passes(Duration::from_secs(20));
    viewer.types(drawer, "this\n");
    viewer.until_it_shows(drawer, "got this.\n>");
}

#[test]
fn a_shell_that_does_not_exist_is_named() {
    let mut world = World::planned("no-shell");
    world.plan.person.shell = "/nowhere/zsh".into();
    world.start();
    let mut viewer = world.viewer();
    let request = viewer.begins_to_open(opening(&["/bin/cat"]));
    assert_eq!(
        viewer.outcome_of(request),
        Outcome::Refused(Refusal::ShellNotStarted)
    );
}

#[test]
fn a_program_that_the_system_refuses_to_start_ends_with_the_reason_in_its_terminal() {
    let world = World::named("not-started-by-the-system");
    let script = world.base.join("script");
    write_program(&script, "#!/no/such/program\n");
    let mut viewer = world.viewer();
    let agent = viewer.opens(&[script.to_str().unwrap()]).agent;
    assert_eq!(viewer.until_it_ended(agent), End::Status(1));
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "No such file or directory");
}

#[test]
fn a_command_that_does_not_run_after_ten_seconds_is_given_up() {
    let mut world = world_whose_shell_waits("timed-out");
    world.start();
    let mut viewer = world.viewer();
    let request = viewer.begins_to_open(opening(&["/bin/cat"]));
    world.wait_for_the_file("shells", "\n");
    let shell: i32 = world.file("shells").trim().parse().unwrap();
    world.time_passes(Duration::from_secs(9));
    viewer.ping();
    assert!(!viewer.outcomes.contains_key(&request));
    world.time_passes(Duration::from_secs(1));
    assert_eq!(
        viewer.outcome_of(request),
        Outcome::Refused(Refusal::StartTimedOut)
    );
    wait_until_it_is_gone(shell);
    assert_eq!(world.programs_that_ran(), [0_i32; 0]);
}

#[test]
fn a_start_that_fails_leaves_an_ended_and_a_new_agent_as_they_were() {
    let mut world = World::named("as-they-were");
    let program = world.base.join("agent");
    let name = program.to_str().unwrap().to_owned();
    write_program(
        &program,
        "#!/bin/sh\nfor n in $(seq 40); do echo \"row $n\"; done\necho an error\nexit 1\n",
    );
    let mut viewer = world.viewer();
    let agent = viewer.opens(&[&name]).agent;
    viewer.until_it_ended(agent);
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "an error");
    viewer.ping();
    let before = rows_of_all(&mut viewer, agent);
    assert_eq!(before[0], "row 1");
    fs::remove_file(&program).unwrap();
    assert_eq!(viewer.starts(agent), missing(&name));
    viewer.ping();
    assert_eq!(viewer.state_of(agent), Some(State::Ended(End::Status(1))));
    assert!(viewer.picture(agent).text().contains("an error"));
    assert_eq!(rows_of_all(&mut viewer, agent), before);
    world.start_again();
    let mut viewer = world.viewer();
    assert_eq!(viewer.starts(agent), missing(&name));
    assert_eq!(viewer.state_of(agent), Some(State::NotStarted));
}

#[test]
fn a_terminal_whose_folder_is_there_again_can_be_started() {
    let world = World::named("folder-again");
    let folder = world.base.join("work");
    fs::create_dir(&folder).unwrap();
    let name = folder.to_str().unwrap().to_owned();
    let mut viewer = world.viewer();
    let request = viewer.begins_to_open(Opening {
        folder: name.clone(),
        ..opening(&["/bin/pwd"])
    });
    let agent = viewer.tab_of(request).agent;
    viewer.until_it_ended(agent);
    fs::remove_dir(&folder).unwrap();
    assert_eq!(
        viewer.starts(agent),
        Outcome::Refused(Refusal::FolderMissing {
            folder: name.clone()
        })
    );
    fs::create_dir(&folder).unwrap();
    assert_eq!(viewer.starts(agent), Outcome::Accepted);
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "/work");
}

#[test]
fn two_starts_of_one_terminal_run_one_program_and_get_one_outcome() {
    let mut world = world_whose_shell_waits("two-starts");
    world.start();
    let agent = not_started_agent(&mut world, &["/bin/cat"]);
    let ran = world.programs_that_ran().len();
    let mut viewers = [world.viewer(), world.viewer()];
    let requests = viewers
        .each_mut()
        .map(|viewer| viewer.begins_to_start(agent));
    viewers.iter_mut().for_each(Viewer::ping);
    world.holds(GO);
    for (viewer, request) in viewers.iter_mut().zip(requests) {
        assert_eq!(viewer.outcome_of(request), Outcome::Accepted);
    }
    assert_eq!(world.programs_that_ran().len(), ran + 1);
    assert_eq!(
        viewers[0].starts(agent),
        Outcome::Refused(Refusal::AlreadyRunning)
    );
    let programs = world.programs_that_ran();
    assert_eq!(programs.len(), ran + 1);
    assert!(is_there(programs[ran]));
}

#[test]
fn two_starts_that_fail_together_get_the_same_refusal() {
    let mut world = world_whose_shell_waits("fail-together");
    world.start();
    let program = world.base.join("agent");
    let name = program.to_str().unwrap().to_owned();
    write_program(&program, "#!/bin/sh\nexec cat\n");
    let agent = not_started_agent(&mut world, &[&name]);
    fs::remove_file(program).unwrap();
    let ran = world.programs_that_ran().len();
    let mut viewers = [world.viewer(), world.viewer()];
    let requests = viewers
        .each_mut()
        .map(|viewer| viewer.begins_to_start(agent));
    viewers.iter_mut().for_each(Viewer::ping);
    world.holds(GO);
    for (viewer, request) in viewers.iter_mut().zip(requests) {
        assert_eq!(viewer.outcome_of(request), missing(&name));
    }
    assert_eq!(world.programs_that_ran().len(), ran);
}

#[test]
fn requests_after_a_start_that_takes_long_are_answered_before_it() {
    let mut world = world_whose_shell_waits("takes-long");
    world.holds(GO);
    world.start();
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat").number;
    for (program, is_missing) in [("/bin/cat", false), ("no-such-program", true)] {
        world.holds_no_more(GO);
        let slow = viewer.begins_to_open(opening(&[program]));
        names_another_tab_meanwhile(&mut viewer, slow, tab);
        world.holds(GO);
        let outcome = viewer.outcome_of(slow);
        assert_eq!(outcome == missing(program), is_missing);
        assert_eq!(matches!(outcome, Outcome::AcceptedWithTab(_)), !is_missing);
    }
}

#[test]
fn a_tab_that_is_closed_during_its_start_runs_no_program() {
    let mut world = world_whose_shell_waits("closed-in-between");
    world.start();
    let agent = not_started_agent(&mut world, &["/bin/cat"]);
    let ran = world.programs_that_ran().len();
    let shells = world.file("shells").lines().count();
    let mut viewer = world.viewer();
    let request = viewer.begins_to_start(agent);
    wait_until("the shell of the start", || {
        world.file("shells").lines().count() > shells
    });
    let mut other = world.viewer();
    let tab = other.tabs[0].number;
    other.changes(TabChange::Close {
        tab,
        is_confirmed: true,
    });
    assert_eq!(
        viewer.outcome_of(request),
        Outcome::Refused(Refusal::TerminalUnknown)
    );
    let shell = world.file("shells").lines().last().unwrap().parse();
    wait_until_it_is_gone(shell.unwrap());
    assert_eq!(world.programs_that_ran().len(), ran);
}

#[test]
fn a_start_without_a_descriptor_is_refused_and_the_programs_go_on() {
    let mut world = World::planned("no-descriptor");
    world.limit_of_open_files = Some("-n 64");
    world.plan.connections_beside_the_viewers = 128;
    world.start();
    let mut viewer = world.viewer();
    let running = viewer.opens_lines("exec cat").agent;
    let silent = (0..70).map(|_| world.connection()).collect::<Vec<_>>();
    viewer.ping();
    let request = viewer.begins_to_open(opening(&["/bin/cat"]));
    assert_eq!(
        viewer.outcome_of(request),
        Outcome::Refused(Refusal::NoTerminal)
    );
    viewer.shows(&[running]);
    viewer.types(running, "goes on");
    viewer.until_it_shows(running, "goes on");
    drop(silent);
}

fn is_answered_within_a_second(viewer: &mut Viewer) -> bool {
    let a_second = Some(Duration::from_secs(1));
    viewer.stream.set_read_timeout(a_second).unwrap();
    let is_answered = viewer.takes_a_message();
    viewer.stream.set_read_timeout(Some(PATIENCE)).unwrap();
    is_answered
}

#[test]
fn each_descriptor_that_comes_free_is_for_the_next_connection_however_long_it_waited() {
    let mut world = World::planned("one-for-one");
    world.limit_of_open_files = Some("-n 64");
    world.plan.viewers = 128;
    world.start();
    let mut attached = Vec::new();
    let mut waiting = loop {
        let mut viewer = Viewer::over(world.connection(), Purpose::Attach);
        if !is_answered_within_a_second(&mut viewer) {
            break viewer;
        }
        attached.push(viewer);
    };
    thread::sleep(LONGER_THAN_A_FIRST_MESSAGE_MAY_TAKE);
    attached.truncate(attached.len() - 1);
    waiting.ping();

    let mut reporter = Viewer::over(world.connection(), Purpose::Report);
    assert!(!is_answered_within_a_second(&mut reporter));
    attached.truncate(attached.len() - 1);
    assert!(reporter.takes_a_message());

    let mut app = UnixStream::connect(world.socket_for_acts()).unwrap();
    app.write_all(&FAULTY_ACT).unwrap();
    assert!(!is_closed(&mut app, Duration::from_secs(1)));
    attached.truncate(attached.len() - 1);
    assert!(is_closed(&mut app, PATIENCE));
}

#[test]
fn a_viewer_that_finds_no_descriptor_waits_and_costs_nothing() {
    let mut world = World::planned("waits");
    world.limit_of_open_files = Some("-n 64");
    world.plan.viewers = 128;
    world.start();
    let attach = first_message(Purpose::Attach);
    let mut viewers = (0..80)
        .map(|_| Viewer::that_begins_with(world.connection(), &attach))
        .collect::<Vec<_>>();
    viewers[0].ping();
    let before = world.time_that_it_computed();
    thread::sleep(Duration::from_secs(1));
    let seconds = |text: &str| {
        let last = text.trim().rsplit(':').next().unwrap();
        last.parse::<f64>().unwrap()
    };
    let computed = seconds(&world.time_that_it_computed()) - seconds(&before);
    assert!(computed < 0.05, "{computed} seconds");
    let stayed = viewers.split_off(40);
    drop(viewers);
    for mut viewer in stayed {
        viewer.ping();
    }
    world.viewer().ping();
}
