#![cfg(test)]

use hanji_protocol::answer::{InputRefusal, Outcome};
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::viewer::{Colours, FromViewer, Input, InputSource, Rgb};

use crate::connections::{
    READINGS_AFTER_WHICH_NOTHING_MORE_FITS, begins_to_read_wide_rows, viewer_that_showed_wide_rows,
};
use crate::viewer::{Viewer, room};
use crate::world::{LogLine, World, wait_until};

const PIECES: [usize; 3] = [64 * 1024, 1024, 10];
const TEN_BYTES: &str = "0123456789";
const ANSWER_FOR_THE_BACKGROUND: &str = "\u{1b}]11;rgb:1010/2020/3030";
const ANSWER_FOR_THE_CURSOR: &str = "\u{1b}[1;1R";

const fn background(red: u8, green: u8, blue: u8) -> FromViewer {
    let color = Rgb { red, green, blue };
    FromViewer::Colours(Colours {
        text: color,
        background: color,
    })
}

pub fn program_that_reads_when_told(
    world: &World,
    viewer: &mut Viewer,
    file: &str,
) -> TerminalNumber {
    let agent = viewer
        .opens_lines(&format!(
            "stty raw -echo; echo ready; until [ -e {} ]; do sleep 0.02; done; exec cat > {}",
            world.path("go"),
            world.path(file)
        ))
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    agent
}

fn fills_its_input(viewer: &mut Viewer, terminal: TerminalNumber) -> usize {
    let mut given = 0;
    for piece in PIECES {
        loop {
            let refusals = viewer.input_refusals.len();
            viewer.types(terminal, &"a".repeat(piece));
            viewer.ping();
            if viewer.input_refusals.len() > refusals {
                break;
            }
            given += piece;
        }
    }
    given
}

fn types_with_known_refusals(viewer: &mut Viewer, terminal: TerminalNumber, typed: (&str, u64)) {
    viewer.send(&FromViewer::Input(Input {
        terminal,
        source: InputSource::Typed,
        known_refusals_with_input_full: typed.1,
        bytes: typed.0.as_bytes().to_vec(),
    }));
}

fn asks_for_the_background(world: &World, viewer: &mut Viewer, file: &str) {
    viewer.opens_lines(&format!(
        "stty raw -echo; printf '\\033]11;?\\033\\\\\\033[6n'; exec cat > {}",
        world.path(file)
    ));
    world.wait_for_the_file(file, ANSWER_FOR_THE_CURSOR);
}

#[test]
fn input_that_finds_no_room_is_refused_whole_and_holds_up_no_other_terminal() {
    let world = World::named("input-full");
    let mut viewer = world.viewer();
    let full = program_that_reads_when_told(&world, &mut viewer, "read");
    let other = viewer.opens_lines("exec cat").agent;
    let given = fills_its_input(&mut viewer, full);
    let refusals = viewer.input_refusals.len();
    viewer.types(full, TEN_BYTES);
    viewer.shows(&[other]);
    viewer.types(other, TEN_BYTES);
    viewer.until_it_shows(other, TEN_BYTES);
    viewer.ping();
    assert_eq!(viewer.input_refusals.len(), refusals + 1);
    assert_eq!(
        viewer.input_refusals.last(),
        Some(&(full, InputRefusal::InputFull))
    );
    world.holds("go");
    wait_until("all that waited", || world.file("read").len() >= given);
    viewer.types(full, "the end");
    world.wait_for_the_file("read", "the end");
    assert_eq!(world.file("read"), "a".repeat(given) + "the end");
}

#[test]
fn each_refusal_of_input_and_of_a_room_comes_although_nothing_more_fits_for_its_viewer() {
    let world = World::named("refused-behind");
    let (mut viewer, wide) = viewer_that_showed_wide_rows(&world);
    let full = program_that_reads_when_told(&world, &mut viewer, "read");
    fills_its_input(&mut viewer, full);
    viewer.shows(&[wide, full]);
    viewer.ping();
    let refusals = viewer.input_refusals.len();
    begins_to_read_wide_rows(&mut viewer, (wide, READINGS_AFTER_WHICH_NOTHING_MORE_FITS));
    world.viewer().ping();
    for _ in 0..3 {
        viewer.types(full, TEN_BYTES);
    }
    viewer.has_room(wide, room(1_001, 24));
    world.viewer().ping();
    viewer.ping();
    assert_eq!(
        viewer.input_refusals.split_off(refusals),
        [(full, InputRefusal::InputFull); 3]
    );
    assert_eq!(viewer.size_refusals, [wide]);
}

fn times_that_the_input_was_full(world: &World) -> usize {
    let is_told_of = |line: &LogLine| line.limit.as_deref() == Some("input-full");
    world.log().iter().filter(|line| is_told_of(line)).count()
}

fn wait_until_the_log_holds_what_happened(world: &World) {
    let attached = || {
        let log = world.log();
        log.iter()
            .filter(|line| line.kind == "viewer-attached")
            .count()
    };
    let before = attached();
    drop(world.viewer());
    wait_until("a viewer in the log", || attached() > before);
}

#[test]
fn a_reply_of_the_engine_that_finds_no_room_is_dropped_and_logged() {
    let world = World::named("reply-full");
    let mut viewer = world.viewer();
    let agent = viewer
        .opens_lines(&format!(
            "stty raw -echo; echo ready; until [ -e {} ]; do sleep 0.02; done; printf '\\033[6n'
             until [ -e {} ]; do sleep 0.02; done; exec cat > {}",
            world.path("asks"),
            world.path("go"),
            world.path("read")
        ))
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    let mut given = fills_its_input(&mut viewer, agent);
    let refusals = viewer.input_refusals.len();
    while viewer.input_refusals.len() == refusals {
        viewer.types(agent, "a");
        viewer.ping();
        given += 1;
    }
    given -= 1;
    wait_until_the_log_holds_what_happened(&world);
    let before = times_that_the_input_was_full(&world);
    world.holds("asks");
    wait_until("the reply in the log", || {
        times_that_the_input_was_full(&world) > before
    });
    assert_eq!(times_that_the_input_was_full(&world), before + 1);
    world.holds("go");
    wait_until("all that waited", || world.file("read").len() >= given);
    viewer.types(agent, "the end");
    world.wait_for_the_file("read", "the end");
    assert_eq!(world.file("read"), "a".repeat(given) + "the end");
}

#[test]
fn input_that_was_on_its_way_at_a_refusal_is_refused_until_the_viewer_knows_of_it() {
    let world = World::named("on-its-way");
    let mut viewer = world.viewer();
    let agent = program_that_reads_when_told(&world, &mut viewer, "read");
    let given = fills_its_input(&mut viewer, agent);
    let known = u64::try_from(viewer.input_refusals.len()).unwrap();
    types_with_known_refusals(&mut viewer, agent, (TEN_BYTES, known));
    viewer.ping();
    world.holds("go");
    wait_until("all that waited", || world.file("read").len() == given);
    types_with_known_refusals(&mut viewer, agent, ("\r", known));
    viewer.ping();
    let refused = viewer
        .input_refusals
        .split_off(usize::try_from(known).unwrap());
    assert_eq!(refused, [(agent, InputRefusal::InputFull); 2]);
    types_with_known_refusals(&mut viewer, agent, ("ls", known + 2));
    world.wait_for_the_file("read", "ls");
    assert_eq!(world.file("read"), "a".repeat(given) + "ls");
}

#[test]
fn input_for_a_terminal_without_a_running_program_is_refused_and_never_read() {
    let mut world = World::named("not-running");
    let go = world.path("go");
    std::fs::write(
        world.home().join(".zshrc"),
        format!("until [ -e {go} ]; do sleep 0.02; done\n"),
    )
    .unwrap();
    world.holds("go");
    let file = world.path("read");
    let agent = world
        .viewer()
        .opens_lines(&format!("stty raw -echo; exec cat > {file}"))
        .agent;
    world.start_again();
    world.holds_no_more("go");
    let mut viewer = world.viewer();
    viewer.types(agent, "before");
    let request = viewer.begins_to_start(agent);
    viewer.types(agent, "meanwhile");
    viewer.ping();
    assert_eq!(
        viewer.input_refusals,
        [(agent, InputRefusal::NotRunning); 2]
    );
    world.holds("go");
    assert_eq!(viewer.outcome_of(request), Outcome::Accepted);
    wait_until("the program that reads", || {
        std::fs::read(world.base.join("read")).is_ok_and(|read| read.is_empty())
    });
    viewer.types(agent, "after");
    world.wait_for_the_file("read", "after");
    assert_eq!(world.file("read"), "after");
}

#[test]
fn a_program_gets_no_colour_before_a_viewer_sent_one() {
    let world = World::named("no-colour");
    let mut viewer = world.viewer();
    asks_for_the_background(&world, &mut viewer, "answers");
    assert_eq!(world.file("answers"), ANSWER_FOR_THE_CURSOR);
}

#[test]
fn a_program_gets_the_colour_of_a_viewer_that_has_left() {
    let world = World::named("colour-left");
    let mut first = world.viewer();
    first.send(&background(0x10, 0x20, 0x30));
    first.ping();
    drop(first);
    asks_for_the_background(&world, &mut world.viewer(), "answers");
    assert!(world.file("answers").starts_with(ANSWER_FOR_THE_BACKGROUND));
}

#[test]
fn a_program_gets_the_colour_that_was_sent_last() {
    let world = World::named("last-colour");
    let mut viewers = [world.viewer(), world.viewer()];
    viewers[0].send(&background(0x10, 0x20, 0x30));
    viewers[0].ping();
    viewers[1].send(&background(0xFF, 0xFF, 0xFF));
    viewers[1].ping();
    asks_for_the_background(&world, &mut viewers[0], "answers");
    assert!(
        world
            .file("answers")
            .starts_with("\u{1b}]11;rgb:ffff/ffff/ffff")
    );
}
