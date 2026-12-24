#![cfg(test)]

use std::fs;

use hanji_protocol::answer::{Outcome, Refusal, WouldStop};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::{Opening, Tab, TabChange};
use hanji_protocol::terminal::Status;

use crate::viewer::{ROOM, Viewer, opening};
use crate::world::World;

const LINES_OF_AN_IDLE_AGENT: &str = "printf '\\033]7501;state=idle\\033\\\\'; exec cat";
const LINES_OF_A_WORKING_AGENT: &str = "printf '\\033]7501;state=working\\033\\\\'; exec cat";

fn name(tab: TabNumber, name: &str) -> TabChange {
    TabChange::Name {
        tab,
        name: name.to_owned(),
    }
}

const fn close(tab: TabNumber, is_confirmed: bool) -> TabChange {
    TabChange::Close { tab, is_confirmed }
}

fn only_when_there_is_none(folder: &str) -> Opening {
    Opening {
        folder: folder.to_owned(),
        only_when_there_is_none: true,
        ..opening(&["/bin/cat"])
    }
}

fn tab_with_a_drawer(world: &World, viewer: &mut Viewer, agent: (&str, Status)) -> Tab {
    let (lines, status) = agent;
    let tab = viewer.opens_lines(lines);
    viewer.until_it_reports(tab.agent, status);
    let drawer = viewer.opens_a_drawer_in(tab.number);
    types_and_waits(world, viewer, (drawer, "true"));
    viewer.tab(tab.number)
}

fn types_and_waits(world: &World, viewer: &mut Viewer, typed: (TerminalNumber, &str)) {
    let (terminal, command) = typed;
    let file = "typed-in-the-drawer";
    fs::write(world.base.join(file), "").unwrap();
    viewer.types(
        terminal,
        &format!("{command}; echo done > {}\n", world.path(file)),
    );
    world.wait_for_the_file(file, "done\n");
}

fn sleeps_in_the_drawer(world: &World, viewer: &mut Viewer, tab: &Tab) {
    viewer.types(
        tab.drawer.unwrap(),
        &format!("sh -c 'echo > {}; exec sleep 100'\n", world.path("sleeps")),
    );
    world.wait_for_the_file("sleeps", "\n");
}

#[test]
fn a_request_for_a_terminal_that_was_closed_gets_terminal_unknown() {
    let world = World::named("unknown");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat");
    viewer.changes(close(tab.number, true));
    assert_eq!(
        viewer.starts(tab.agent),
        Outcome::Refused(Refusal::TerminalUnknown)
    );
    assert_eq!(
        viewer.reads_history(tab.agent, (0, 1)),
        Err(Refusal::TerminalUnknown)
    );
}

#[test]
fn the_list_with_a_change_comes_before_the_answer_to_its_request() {
    let world = World::named("before");
    let mut viewer = world.viewer();
    let number = viewer.opens_lines("exec cat").number;
    viewer.forgets();
    let request = viewer.begins_to_change(name(number, "renamed"));
    assert_eq!(viewer.outcome_of(request), Outcome::Accepted);
    let list = viewer.place_of(|message| {
        matches!(message, FromHolder::Tabs(tabs)
            if tabs.iter().any(|tab| tab.name == "renamed"))
    });
    assert!(list < viewer.place_of_the_answer_to(request));
}

#[test]
fn each_request_is_accepted_and_its_change_is_in_the_list_by_then() {
    let world = World::named("each-change");
    let mut viewer = world.viewer();
    let other = viewer.opens_lines("exec cat").number;
    let tab = viewer.opens_lines("exec cat").number;
    assert_eq!(viewer.changes(name(tab, "renamed")), Outcome::Accepted);
    assert_eq!(viewer.tab(tab).name, "renamed");
    let to_the_front = TabChange::Move {
        tab,
        place_from_1: 1,
    };
    assert_eq!(viewer.changes(to_the_front), Outcome::Accepted);
    let order = viewer.tabs.iter().map(|tab| tab.number).collect::<Vec<_>>();
    assert_eq!(order, [tab, other]);
    viewer.opens_a_drawer_in(tab);
    assert!(viewer.tab(tab).drawer_is_open);
    let without_the_drawer = TabChange::CloseDrawer { tab };
    assert_eq!(viewer.changes(without_the_drawer), Outcome::Accepted);
    assert!(!viewer.tab(tab).drawer_is_open);
    assert_eq!(viewer.changes(close(tab, true)), Outcome::Accepted);
    assert!(viewer.tabs.iter().all(|other| other.number != tab));
    assert_eq!(
        viewer.changes(name(tab, "too late")),
        Outcome::Refused(Refusal::NoSuchTab)
    );
    viewer.ping();
}

#[test]
fn an_opening_that_is_wanted_only_when_there_is_none_names_the_first_tab() {
    let world = World::named("first-tab");
    let mut viewer = world.viewer();
    let first = viewer.opens_lines("exec cat").number;
    let second = viewer.opens_lines("exec cat").number;
    assert_ne!(first, second);
    assert_eq!(
        viewer.changes(TabChange::Open(only_when_there_is_none("/"))),
        Outcome::AcceptedWithTab(first)
    );
    assert_eq!(world.programs_that_ran().len(), 2);
}

#[test]
fn two_viewers_that_want_the_first_tab_get_the_same_one() {
    let world = World::named("same-tab");
    let mut viewers = [world.viewer(), world.viewer()];
    let requests = viewers
        .each_mut()
        .map(|viewer| viewer.begins_to_open(only_when_there_is_none("/")));
    let [first, second] = &mut viewers;
    assert_eq!(
        first.outcome_of(requests[0]),
        second.outcome_of(requests[1])
    );
    assert_eq!(first.tabs.len(), 1);
    assert_eq!(world.programs_that_ran().len(), 1);
}

#[test]
fn two_viewers_that_want_the_first_tab_get_the_same_refusal() {
    let world = World::named("same-refusal");
    let mut viewers = [world.viewer(), world.viewer()];
    let requests = viewers
        .each_mut()
        .map(|viewer| viewer.begins_to_open(only_when_there_is_none("/nowhere")));
    for (viewer, request) in viewers.iter_mut().zip(requests) {
        assert_eq!(
            viewer.outcome_of(request),
            Outcome::Refused(Refusal::FolderMissing {
                folder: "/nowhere".to_owned()
            })
        );
        viewer.ping();
        assert_eq!(viewer.tabs, []);
    }
}

#[test]
fn a_tab_keeps_its_number_and_a_new_one_gets_a_number_of_its_own() {
    let mut world = World::named("numbers-kept");
    let mut viewer = world.viewer();
    let kept = viewer.opens_lines("exec cat").number;
    let closed = viewer.opens_lines("exec cat").number;
    viewer.changes(close(closed, true));
    world.start_again();
    let mut viewer = world.viewer();
    let new = viewer.opens_lines("exec cat").number;
    let numbers = viewer.tabs.iter().map(|tab| tab.number).collect::<Vec<_>>();
    assert_eq!(numbers, [kept, new]);
    assert_ne!(new, closed);
}

#[test]
fn a_holder_without_its_records_gives_no_number_a_second_time() {
    let mut world = World::named("numbers-lost");
    let mut viewer = world.viewer();
    let before = [
        viewer.opens_lines("exec cat").number,
        viewer.opens_lines("exec cat").number,
    ];
    world.end();
    fs::write(world.plan.folder.join("records.json"), "{").unwrap();
    world.start();
    let new = world.viewer().opens_lines("exec cat").number;
    assert!(!before.contains(&new));
}

#[test]
fn a_close_names_the_command_in_the_drawer() {
    let world = World::named("drawer-works");
    let mut viewer = world.viewer();
    let agent = (LINES_OF_AN_IDLE_AGENT, Status::Idle);
    let tab = tab_with_a_drawer(&world, &mut viewer, agent);
    sleeps_in_the_drawer(&world, &mut viewer, &tab);
    assert_eq!(
        viewer.changes(close(tab.number, false)),
        Outcome::Refused(Refusal::NeedsConfirmation(WouldStop::TheCommandInTheDrawer))
    );
}

#[test]
fn a_close_names_the_work_of_the_agent_and_both_when_a_command_runs_too() {
    let world = World::named("agent-works");
    let mut viewer = world.viewer();
    let agent = (LINES_OF_A_WORKING_AGENT, Status::Working);
    let tab = tab_with_a_drawer(&world, &mut viewer, agent);
    assert_eq!(
        viewer.changes(close(tab.number, false)),
        Outcome::Refused(Refusal::NeedsConfirmation(WouldStop::TheAgent))
    );
    sleeps_in_the_drawer(&world, &mut viewer, &tab);
    assert_eq!(
        viewer.changes(close(tab.number, false)),
        Outcome::Refused(Refusal::NeedsConfirmation(WouldStop::Both))
    );
}

#[test]
fn a_close_that_a_person_confirmed_closes_the_tab_of_an_agent_that_works() {
    let world = World::named("confirmed");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines(LINES_OF_A_WORKING_AGENT);
    viewer.until_it_reports(tab.agent, Status::Working);
    assert_eq!(viewer.changes(close(tab.number, true)), Outcome::Accepted);
    assert_eq!(viewer.tabs, []);
}

#[test]
fn a_program_behind_the_prompt_asks_for_no_confirmation() {
    let world = World::named("behind");
    let mut viewer = world.viewer();
    let agent = (LINES_OF_AN_IDLE_AGENT, Status::Idle);
    let tab = tab_with_a_drawer(&world, &mut viewer, agent);
    types_and_waits(
        &world,
        &mut viewer,
        (tab.drawer.unwrap(), "{ sleep 100 & }"),
    );
    assert_eq!(viewer.changes(close(tab.number, false)), Outcome::Accepted);
}

#[test]
fn a_drawer_of_an_unknown_tab_is_refused() {
    let world = World::named("no-tab");
    assert_eq!(
        world.viewer().changes(TabChange::OpenDrawer {
            tab: TabNumber(77),
            room: ROOM
        }),
        Outcome::Refused(Refusal::NoSuchTab)
    );
}
