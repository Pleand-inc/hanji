#![cfg(test)]

use std::time::Duration;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::{Room, TerminalNumber};
use hanji_protocol::tabs::TabChange;

use crate::plan::{CLOCK_STANDS_STILL, NO_MEMORY_FOR_A_SIZE, NO_MEMORY_FOR_A_TERMINAL};
use crate::viewer::{ROOM, Viewer, room};
use crate::world::{World, is_there};

const WIDE: Room = room(200, 50);
const A_SECOND_AND_WHAT_THE_STANDING_CLOCK_SWAYS: Duration = Duration::from_millis(1_100);

const LONGER_THAN_BETWEEN_TWO_TRIES: Duration = Duration::from_secs(3);

const LINES_THAT_TELL_SIZES_AND_KEYS: &str = "trap 'stty size >> $0' WINCH; stty -echo; echo ready
     exec 3<&0; cat <&3 >> $0 & while :; do sleep 0.02; done";

fn two_viewers(world: &World) -> (Viewer, Viewer, TerminalNumber) {
    let mut first = world.viewer();
    let told = world.path("told");
    let agent = first
        .opens(&["/bin/sh", "-c", LINES_THAT_TELL_SIZES_AND_KEYS, &told])
        .agent;
    first.shows(&[agent]);
    first.until_it_shows(agent, "ready");
    first.types(agent, "first\n");
    world.wait_for_the_file("told", "first\n");
    let mut second = world.viewer();
    second.shows_in(room(200, 50), &[agent]);
    second.until("a picture", |viewer| viewer.pictures.contains_key(&agent));
    (first, second, agent)
}

#[test]
fn a_viewer_whose_size_gets_no_memory_types_and_changes_no_size() {
    let world = World::named("no-memory-to-type");
    let (mut first, mut second, agent) = two_viewers(&world);
    let before = second.picture(agent).clone();
    world.holds(NO_MEMORY_FOR_A_SIZE);
    second.types(agent, "a\n");
    world.wait_for_the_file("told", "a\n");
    second.ping();
    assert_eq!(second.size_refusals, [agent]);
    assert_eq!(world.file("told"), "first\na\n");
    assert_eq!(second.picture(agent).size, ROOM.size);
    assert_eq!(second.picture(agent).rows, before.rows);
    first.ping();
    assert_eq!(first.size_refusals, []);
}

#[test]
fn a_viewer_that_stays_is_told_that_its_size_got_no_memory() {
    let world = World::named("no-memory-to-stay");
    let (first, mut second, agent) = two_viewers(&world);
    let before = second.picture(agent).clone();
    world.holds(NO_MEMORY_FOR_A_SIZE);
    drop(first);
    second.until("a refusal", |viewer| viewer.size_refusals == [agent]);
    second.types(agent, "still 80\n");
    world.wait_for_the_file("told", "still 80\n");
    second.ping();
    assert_eq!(world.file("told"), "first\nstill 80\n");
    assert_eq!(second.picture(agent).size, ROOM.size);
    assert_eq!(second.picture(agent).rows, before.rows);
}

#[test]
fn a_new_room_that_gets_no_memory_is_refused_to_the_viewer_that_decides() {
    let world = World::named("no-memory-to-grow");
    let (mut first, _second, agent) = two_viewers(&world);
    let before = first.picture(agent).clone();
    world.holds(NO_MEMORY_FOR_A_SIZE);
    first.has_room(agent, room(200, 50));
    first.until("a refusal", |viewer| viewer.size_refusals == [agent]);
    first.types(agent, "still 80\n");
    world.wait_for_the_file("told", "still 80\n");
    assert_eq!(world.file("told"), "first\nstill 80\n");
    first.ping();
    assert_eq!(first.picture(agent).size, ROOM.size);
    assert_eq!(first.picture(agent).rows, before.rows);
}

fn tries_without_memory_for_5_seconds(world: &mut World) {
    for _ in 0..5 {
        world.time_passes(Duration::from_secs(1));
        world.viewer().ping();
    }
}

#[test]
fn a_size_that_got_no_memory_comes_a_second_after_there_is_some_without_a_message() {
    let mut world = World::named("memory-again");
    let (mut first, _second, agent) = two_viewers(&world);
    world.holds(CLOCK_STANDS_STILL);
    world.holds(NO_MEMORY_FOR_A_SIZE);
    first.has_room(agent, WIDE);
    first.until("a refusal", |viewer| viewer.size_refusals == [agent]);
    tries_without_memory_for_5_seconds(&mut world);
    world.holds_no_more(NO_MEMORY_FOR_A_SIZE);
    world.time_passes(A_SECOND_AND_WHAT_THE_STANDING_CLOCK_SWAYS);
    first.until_its_size_is(agent, WIDE.size);
    world.wait_for_the_file("told", "50 200\n");
    first.types(agent, "the end\n");
    world.wait_for_the_file("told", "the end\n");
    assert_eq!(world.file("told"), "first\n50 200\nthe end\n");
    first.ping();
    assert_eq!(first.size_refusals, [agent]);
}

#[test]
fn a_size_that_got_no_memory_wakes_the_holder_until_its_terminal_is_gone() {
    let world = World::named("no-memory-and-gone");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat");
    viewer.shows(&[tab.agent]);
    world.holds(NO_MEMORY_FOR_A_SIZE);
    viewer.has_room(tab.agent, WIDE);
    viewer.until("a refusal", |viewer| viewer.size_refusals == [tab.agent]);
    assert!((0..2).all(|_| world.wakes_by_itself_within(LONGER_THAN_BETWEEN_TWO_TRIES)));
    let closed = viewer.changes(TabChange::Close {
        tab: tab.number,
        is_confirmed: true,
    });
    assert_eq!(closed, Outcome::Accepted);
    assert!((0..5).any(|_| !world.wakes_by_itself_within(LONGER_THAN_BETWEEN_TWO_TRIES)));
}

#[test]
fn a_viewer_whose_size_got_no_memory_decides_from_then_on() {
    let mut world = World::named("decides-without-memory");
    let (mut first, mut second, agent) = two_viewers(&world);
    world.holds(NO_MEMORY_FOR_A_SIZE);
    second.types(agent, "a\n");
    second.until("a refusal", |viewer| viewer.size_refusals == [agent]);
    first.has_room(agent, room(100, 30));
    first.ping();
    tries_without_memory_for_5_seconds(&mut world);
    world.holds_no_more(NO_MEMORY_FOR_A_SIZE);
    world.time_passes(Duration::from_secs(1));
    first.until_its_size_is(agent, WIDE.size);
    world.wait_for_the_file("told", "50 200\n");
    second.types(agent, "the end\n");
    world.wait_for_the_file("told", "the end\n");
    assert_eq!(world.file("told"), "first\na\n50 200\nthe end\n");
    first.ping();
    assert_eq!(first.size_refusals, []);
}

#[test]
fn a_terminal_that_gets_no_memory_is_not_started_and_the_others_go_on() {
    let world = World::named("no-memory-to-start");
    let mut viewer = world.viewer();
    let running = viewer.opens_lines("exec cat").agent;
    world.holds(NO_MEMORY_FOR_A_TERMINAL);
    let request = viewer.begins_to_open(crate::viewer::opening(&["/bin/cat"]));
    assert_eq!(
        viewer.outcome_of(request),
        Outcome::Refused(Refusal::NoMemory)
    );
    let programs = world.programs_that_ran();
    assert_eq!(programs.len(), 1);
    assert!(is_there(programs[0]));
    viewer.shows(&[running]);
    viewer.types(running, "goes on");
    viewer.until_it_shows(running, "goes on");
}
