#![cfg(test)]

use std::io::{ErrorKind, Read};
use std::os::unix::net::UnixStream;
use std::process::Command;
use std::time::Duration;

use hanji_holder::serving::Limits;
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::tabs::{Tab, TabChange};
use rustix::process::getuid;

use crate::viewer::{Viewer, opening};
use crate::world::{World, is_there, wait_until, wait_until_it_is_gone};

const TERMINALS_OF_A_TAB: usize = 2;
const MOST_TABS: usize = 64;
const MOST_TERMINALS: usize = MOST_TABS * TERMINALS_OF_A_TAB;
const MOST_VIEWERS: usize = 16;
const CONNECTIONS_WITHOUT_A_FIRST_MESSAGE: usize = 64;
const APPS: usize = 8;
const UNTIL_A_KILL: Duration = Duration::from_secs(10);
const PROCESSES_TO_SPARE: usize = 300;

fn is_refused_a_terminal(viewer: &mut Viewer, refusal: Refusal) {
    let request = viewer.begins_to_open(opening(&["/bin/cat"]));
    assert_eq!(viewer.outcome_of(request), Outcome::Refused(refusal));
}

fn opens_all_tabs_but_one(world: &World, viewer: &mut Viewer) {
    let served = world.path("served");
    let lines = format!("read line; echo \"$line\" >> {served}; exec cat");
    let tabs = (1..MOST_TABS)
        .map(|_| viewer.opens_lines(&lines))
        .collect::<Vec<Tab>>();
    for tab in tabs {
        let drawer = viewer.opens_a_drawer_in(tab.number);
        viewer.types(tab.agent, "a line\n");
        viewer.types(drawer, &format!("echo a line >> {served}\n"));
    }
    wait_until("a line of each terminal", || {
        world.file("served").lines().count() == MOST_TERMINALS - TERMINALS_OF_A_TAB
    });
}

fn opens_one_that_ignores_the_hang_up(viewer: &mut Viewer) -> Tab {
    let tab = viewer.opens_lines("trap '' HUP; echo ready; while :; do sleep 0.02; done");
    viewer.shows(&[tab.agent]);
    viewer.until_it_shows(tab.agent, "ready");
    let drawer = viewer.opens_a_drawer_in(tab.number);
    viewer.shows(&[drawer]);
    viewer.types(drawer, "trap '' HUP; echo is' 'ready\n");
    viewer.until_it_shows(drawer, "is ready");
    tab
}

fn is_open(mut connection: UnixStream) -> bool {
    if let Err(cause) = connection.set_read_timeout(Some(Duration::from_millis(1))) {
        assert_eq!(cause.kind(), ErrorKind::InvalidInput, "{cause}");
        return false;
    }
    let mut told = Vec::new();
    connection
        .read_to_end(&mut told)
        .is_err_and(|cause| cause.kind() == ErrorKind::WouldBlock)
}

fn serves_its_viewers_and_connections(world: &World, viewer: &mut Viewer) {
    let mut viewers = (1..MOST_VIEWERS)
        .map(|_| world.viewer())
        .collect::<Vec<_>>();
    let silent = (0..CONNECTIONS_WITHOUT_A_FIRST_MESSAGE)
        .map(|_| world.connection())
        .collect::<Vec<_>>();
    let apps = (0..APPS)
        .map(|_| UnixStream::connect(world.socket_for_acts()).unwrap())
        .collect::<Vec<_>>();
    viewers.iter_mut().for_each(Viewer::ping);
    viewer.ping();
    assert!(silent.into_iter().chain(apps).all(is_open));
}

#[test]
fn a_holder_from_a_low_limit_of_open_files_serves_the_most_terminals_and_refuses_one_more() {
    assert_eq!(Limits::default().terminals, MOST_TERMINALS);
    let mut world = World::planned("most-terminals");
    world.limit_of_open_files = Some("-S -n 256");
    world.start();
    let mut viewer = world.viewer();
    opens_all_tabs_but_one(&world, &mut viewer);
    let stubborn = opens_one_that_ignores_the_hang_up(&mut viewer);
    serves_its_viewers_and_connections(&world, &mut viewer);

    is_refused_a_terminal(&mut viewer, Refusal::TooManyTabs);
    let without_a_terminal = Outcome::Refused(Refusal::NoTerminal);
    assert_eq!(viewer.asks_for_the_quick_terminal(), without_a_terminal);
    let programs = world.programs_that_ran();
    assert_eq!(programs.len(), MOST_TERMINALS);
    assert!(programs.iter().copied().all(is_there));

    viewer.changes(TabChange::Close {
        tab: stubborn.number,
        is_confirmed: true,
    });
    is_refused_a_terminal(&mut viewer, Refusal::NoTerminal);
    let (others, closed) = programs.split_at(MOST_TERMINALS - TERMINALS_OF_A_TAB);
    assert!(closed.iter().copied().all(is_there));
    world.time_passes(UNTIL_A_KILL);
    closed.iter().copied().for_each(wait_until_it_is_gone);
    viewer.opens_lines("exec cat");
    viewer.opens_the_quick_terminal();
    assert!(others.iter().copied().all(is_there));
}

fn processes_of_the_user() -> usize {
    let user = getuid().as_raw().to_string();
    let told = Command::new("/bin/ps")
        .args(["-U", &user, "-o", "pid="])
        .output()
        .unwrap();
    String::from_utf8(told.stdout).unwrap().lines().count()
}

#[test]
fn a_start_without_a_process_left_is_refused_until_some_are_given_back() {
    let mut world = World::planned("no-process");
    let most = processes_of_the_user() + PROCESSES_TO_SPARE;
    world.limit_of_open_files = Some(format!("-u {most}").leak());
    world.start();
    let mut viewer = world.viewer();
    let running = viewer.opens_lines("exec cat").agent;
    let mut others = (0..2 * PROCESSES_TO_SPARE)
        .map(|_| Command::new("/bin/sleep").arg("60").spawn().unwrap())
        .collect::<Vec<_>>();
    is_refused_a_terminal(&mut viewer, Refusal::NoTerminal);
    for other in &mut others {
        other.kill().unwrap();
        other.wait().unwrap();
    }
    viewer.opens_lines("exec cat");
    viewer.shows(&[running]);
    viewer.types(running, "goes on");
    viewer.until_it_shows(running, "goes on");
}
