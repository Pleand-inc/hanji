#![cfg(test)]

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::{Room, TerminalNumber};
use hanji_protocol::tabs::Opening;
use hanji_protocol::terminal::Status;
use hanji_protocol::viewer::{InputSource, Shown};

use crate::viewer::{NO_SCREEN, ROOM, Viewer, opening, room};
use crate::world::World;

const WIDE: Room = room(200, 50);
const NARROW: Room = room(100, 30);
const LINES_THAT_TELL_SIZES_AND_INPUT: &str =
    "trap 'stty size >> $0' WINCH; trap 'echo hang-up >> $0' HUP; stty raw -echo
     printf '\\033[?1003h\\033[?1004hready'
     exec 3<&0; cat <&3 >> $0 & while :; do sleep 0.02; done";
const LINES_OF_AN_IDLE_AGENT_THAT_TELLS_SIZES: &str =
    "echo $HANJI_AGENT_SECRET > $0-secret; trap 'stty size >> $0' WINCH; stty raw -echo
     exec 3<&0; cat <&3 >> $0 & printf '\\033]7501;state=idle\\033\\\\ready'
     while :; do sleep 0.02; done";
const LINES_THAT_TELL_THE_SIZE_AT_EACH_KEY: &str = "stty raw -echo; echo ready
     while dd bs=1 count=1 2> /dev/null > /dev/null; do stty size >> $0; done";
const MOTION: &str = "\u{1b}[<35;1;1M";
const FOCUS_IS_LOST: &str = "\u{1b}[O";

struct Two {
    first: Viewer,
    second: Viewer,
    agent: TerminalNumber,
}

fn terminal_of(world: &World, viewer: &mut Viewer, lines: &str) -> TerminalNumber {
    terminal_in(WIDE, (world, viewer), lines)
}

fn terminal_in(room: Room, (world, viewer): (&World, &mut Viewer), lines: &str) -> TerminalNumber {
    let told = world.path("told");
    let request = viewer.begins_to_open(Opening {
        room,
        ..opening(&["/bin/sh", "-c", lines, &told])
    });
    let agent = viewer.tab_of(request).agent;
    viewer.shows_in(room, &[agent]);
    viewer.until_it_shows(agent, "ready");
    agent
}

fn two_viewers_of(world: &World, lines: &str) -> Two {
    let mut first = world.viewer();
    let agent = terminal_of(world, &mut first, lines);
    let mut second = world.viewer();
    second.shows_in(NARROW, &[agent]);
    second.until("a picture", |viewer| viewer.pictures.contains_key(&agent));
    assert_eq!(second.picture(agent).size, WIDE.size);
    Two {
        first,
        second,
        agent,
    }
}

fn two_viewers_of_whom_the_first_typed(world: &World) -> Two {
    let mut two = two_viewers_of(world, LINES_THAT_TELL_SIZES_AND_INPUT);
    two.first.types(two.agent, "1");
    world.wait_for_the_file("told", "1");
    two
}

fn tells_a_key_after(world: &World, viewer: &mut Viewer, told: (TerminalNumber, &str)) {
    viewer.gives(told.0, (InputSource::Report, b"."));
    world.wait_for_the_file("told", ".");
    assert_eq!(world.file("told"), format!("{}.", told.1));
}

#[test]
fn a_viewer_that_shows_a_terminal_and_does_not_type_changes_no_size() {
    let world = World::named("does-not-type");
    let mut two = two_viewers_of(&world, LINES_THAT_TELL_SIZES_AND_INPUT);
    tells_a_key_after(&world, &mut two.second, (two.agent, ""));
    two.second.ping();
    assert_eq!(two.second.picture(two.agent).size, WIDE.size);
}

#[test]
fn a_viewer_that_types_decides_the_size_with_one_signal() {
    let world = World::named("types");
    let mut two = two_viewers_of_whom_the_first_typed(&world);
    assert_eq!(two.second.picture(two.agent).size, WIDE.size);
    two.second.types(two.agent, "2");
    two.first.until_its_size_is(two.agent, NARROW.size);
    world.wait_for_the_file("told", "30 100\n");
    two.second.gives(two.agent, (InputSource::Report, b"."));
    world.wait_for_the_file("told", ".");
    let told = world.file("told");
    assert_eq!(told.matches("30 100\n").count(), 1);
    assert_eq!(told.replace("30 100\n", ""), "12.");
}

#[test]
fn a_program_finds_the_new_size_when_it_reads_the_key() {
    let world = World::named("size-before-key");
    let mut two = two_viewers_of(&world, LINES_THAT_TELL_THE_SIZE_AT_EACH_KEY);
    two.first.types(two.agent, "1");
    world.wait_for_the_file("told", "50 200\n");
    two.second.types(two.agent, "2");
    world.wait_for_the_file("told", "30 100\n");
    assert_eq!(world.file("told"), "50 200\n30 100\n");
}

#[test]
fn reports_of_the_mouse_and_of_the_focus_change_no_size() {
    let world = World::named("reports");
    let mut two = two_viewers_of_whom_the_first_typed(&world);
    for report in [MOTION, FOCUS_IS_LOST] {
        two.second
            .gives(two.agent, (InputSource::Report, report.as_bytes()));
    }
    let told = format!("1{MOTION}{FOCUS_IS_LOST}");
    tells_a_key_after(&world, &mut two.second, (two.agent, &told));
    two.first.ping();
    assert_eq!(two.first.picture(two.agent).size, WIDE.size);
}

#[test]
fn a_new_room_counts_when_its_viewer_decides_and_not_otherwise() {
    let world = World::named("rooms");
    let mut two = two_viewers_of_whom_the_first_typed(&world);
    two.second.has_room(two.agent, room(90, 20));
    two.second.ping();
    assert_eq!(world.file("told"), "1");
    let new = room(120, 40);
    two.first.has_room(two.agent, new);
    two.first.until_its_size_is(two.agent, new.size);
    world.wait_for_the_file("told", "40 120\n");
    tells_a_key_after(&world, &mut two.first, (two.agent, "140 120\n"));
}

#[test]
fn a_text_from_outside_changes_no_size_and_not_who_decides_it() {
    let world = World::named("text-beside-two");
    let mut two = two_viewers_of(&world, LINES_OF_AN_IDLE_AGENT_THAT_TELLS_SIZES);
    world.agent_reports_the_session("told-secret", "s1");
    two.first.types(two.agent, "1");
    world.wait_for_the_file("told", "1");
    assert_eq!(world.sends_a_text("s1", "a"), Outcome::Accepted);
    world.wait_for_the_file("told", "1a\r");
    let new = room(120, 40);
    two.first.has_room(two.agent, new);
    two.first.until_its_size_is(two.agent, new.size);
    world.wait_for_the_file("told", "40 120\n");
    tells_a_key_after(&world, &mut two.first, (two.agent, "1a\r40 120\n"));
}

#[test]
fn a_text_from_outside_changes_no_size_of_a_terminal_that_nobody_shows() {
    let world = World::named("text-beside-none");
    let mut viewer = world.viewer();
    let told = world.path("told");
    let lines = LINES_OF_AN_IDLE_AGENT_THAT_TELLS_SIZES;
    let agent = viewer.opens(&["/bin/sh", "-c", lines, &told]).agent;
    viewer.until_it_reports(agent, Status::Idle);
    world.agent_reports_the_session("told-secret", "s1");
    assert_eq!(world.sends_a_text("s1", "a"), Outcome::Accepted);
    tells_a_key_after(&world, &mut viewer, (agent, "a\r"));
    viewer.ping();
    assert_eq!(viewer.terminals[&agent].size, Some(ROOM.size));
}

#[test]
fn the_size_goes_back_when_the_viewer_that_decided_leaves_or_shows_another_terminal() {
    let world = World::named("goes-back");
    let mut two = two_viewers_of_whom_the_first_typed(&world);
    let other = two.second.opens_lines("exec cat").agent;
    two.second.types(two.agent, "2");
    two.first.until_its_size_is(two.agent, NARROW.size);
    two.second.shows_in(NARROW, &[other]);
    two.first.until_its_size_is(two.agent, WIDE.size);
    two.second.shows_in(NARROW, &[two.agent]);
    two.second.types(two.agent, "3");
    two.first.until_its_size_is(two.agent, NARROW.size);
    drop(two.second);
    two.first.until_its_size_is(two.agent, WIDE.size);
}

#[test]
fn the_end_of_another_viewer_gives_the_program_one_signal_of_a_new_size_alone() {
    let world = World::named("one-entry");
    let mut two = two_viewers_of_whom_the_first_typed(&world);
    drop(two.first);
    two.second.until_its_size_is(two.agent, NARROW.size);
    world.wait_for_the_file("told", "30 100\n");
    tells_a_key_after(&world, &mut two.second, (two.agent, "130 100\n"));
}

#[test]
fn the_end_of_the_last_viewer_gives_the_program_nothing() {
    let world = World::named("no-entry");
    let mut viewer = world.viewer();
    let agent = terminal_of(&world, &mut viewer, LINES_THAT_TELL_SIZES_AND_INPUT);
    drop(viewer);
    let mut closed = world.viewer();
    closed.shows_in(WIDE, &[agent]);
    closed.send_bytes(&[0; 4]);
    closed.until_it_is_closed();
    let mut later = world.viewer();
    later.gives(agent, (InputSource::Report, b"."));
    world.wait_for_the_file("told", ".");
    assert_eq!(world.file("told"), ".");
    let size = later.terminals[&agent].size;
    assert_eq!(size, Some(WIDE.size));
}

#[test]
fn a_room_outside_the_limits_is_refused_and_changes_nothing() {
    let world = World::named("outside");
    let mut viewer = world.viewer();
    let agent = terminal_in(ROOM, (&world, &mut viewer), LINES_THAT_TELL_SIZES_AND_INPUT);
    viewer.types(agent, "1");
    world.wait_for_the_file("told", "1");
    viewer.ping();
    let before = viewer.picture(agent).clone();
    viewer.has_room(agent, room(1_001, 24));
    viewer.until("a refusal", |viewer| viewer.size_refusals == [agent]);
    tells_a_key_after(&world, &mut viewer, (agent, "1"));
    viewer.ping();
    assert_eq!(viewer.picture(agent).size, ROOM.size);
    assert_eq!(viewer.picture(agent).rows, before.rows);
}

#[test]
fn a_terminal_is_not_opened_with_a_room_outside_the_limits() {
    let world = World::named("no-columns");
    let mut viewer = world.viewer();
    let request = viewer.begins_to_open(Opening {
        room: room(0, 24),
        ..opening(&["/bin/cat"])
    });
    assert_eq!(
        viewer.outcome_of(request),
        Outcome::Refused(Refusal::SizeRefused)
    );
    assert_eq!(world.programs_that_ran(), [0_i32; 0]);
}

#[test]
fn a_viewer_goes_on_showing_what_it_showed_when_a_room_is_refused() {
    let world = World::named("goes-on-showing");
    let mut viewer = world.viewer();
    let first = viewer.opens_lines("exec cat").agent;
    let second = viewer.opens_lines("exec cat").agent;
    viewer.shows(&[first]);
    let refused = viewer.asks_to_show(&[Shown {
        terminal: second,
        room: room(ROOM.size.columns, 0),
        since: None,
    }]);
    assert_eq!(refused, Outcome::Refused(Refusal::SizeRefused));
    viewer.types(first, "still shown");
    viewer.until_it_shows(first, "still shown");
    assert_eq!(viewer.screens_of(second), NO_SCREEN);
}
