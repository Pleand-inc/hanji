#![cfg(test)]

use hanji_protocol::answer::Outcome;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::Status;

use crate::plan::WORDS_THAT_MAKE_THE_ENGINE_FAIL;
use crate::viewer::{NO_SCREEN, Viewer, text_of};
use crate::world::{World, is_there, wait_until};

const PROBE: &str = env!("CARGO_BIN_EXE_hanji-holder-probe");

fn failures_in_the_log(world: &World) -> usize {
    world
        .log()
        .iter()
        .filter(|line| line.kind == "engine-failed")
        .count()
}

fn history_of(viewer: &mut Viewer, terminal: TerminalNumber) -> Vec<String> {
    let parts = viewer.reads_history(terminal, (0, 1_000)).unwrap();
    parts
        .iter()
        .flat_map(|part| &part.rows)
        .map(text_of)
        .collect()
}

#[test]
fn a_program_whose_drawing_breaks_each_engine_is_told_to_draw_once() {
    let world = World::named("drawing");
    let mut viewer = world.viewer();
    let [file, begin, go] = ["signals", "begin", "go"].map(|name| world.path(name));
    let agent = viewer
        .opens_lines(&format!(
            "trap 'echo drawn >> {file}; echo {WORDS_THAT_MAKE_THE_ENGINE_FAIL}' WINCH
             until [ -e {begin} ]; do sleep 0.02; done
             echo {WORDS_THAT_MAKE_THE_ENGINE_FAIL}
             until [ -e {go} ]; do sleep 0.02; done
             echo runs on >> {file}
             while :; do sleep 0.02; done"
        ))
        .agent;
    viewer.shows(&[agent]);
    world.holds("begin");
    wait_until("the second fault", || failures_in_the_log(&world) >= 2);
    viewer.ping();
    world.holds("go");
    world.wait_for_the_file("signals", "runs on\n");
    assert_eq!(world.file("signals"), "drawn\nruns on\n");
    viewer.types(agent, "typed after the faults");
    viewer.until_it_shows(agent, "typed after the faults");
    assert_eq!(failures_in_the_log(&world), 2);
}

#[test]
fn a_program_finds_a_cell_of_another_width_alone_after_the_fault() {
    let world = World::named("another-width");
    let mut viewer = world.viewer();
    let size = world.path("size");
    let go = world.path("go");
    let agent = viewer
        .opens_lines(&format!(
            "trap '{PROBE} size > {size}' WINCH
             echo before the fault
             read line
             echo {WORDS_THAT_MAKE_THE_ENGINE_FAIL}
             until [ -e {go} ]; do sleep 0.02; done
             echo next
             exec cat"
        ))
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "before the fault");
    viewer.types(agent, "\n");
    world.wait_for_the_file("size", "pixels");
    let told = world.file("size");
    assert!(
        [720, 560]
            .map(|width| format!("80 columns 24 rows {width} by 384 pixels"))
            .contains(&told.trim().to_owned()),
        "{told}"
    );
    viewer.until("an empty screen", |viewer| {
        viewer.picture(agent).text().trim().is_empty()
    });
    viewer.forgets();
    viewer.ping();
    assert_eq!(viewer.screens_of(agent), NO_SCREEN);
    world.holds("go");
    viewer.until_it_shows(agent, "next");
    assert_eq!(viewer.picture(agent).text().trim(), "next");
}

#[test]
fn the_sequence_numbers_name_another_engine_after_a_fault_and_after_a_start() {
    let world = World::named("another-engine");
    let mut viewer = world.viewer();
    let go = world.path("go");
    let agent = viewer
        .opens_lines(&format!(
            "echo ready; read line
             echo {WORDS_THAT_MAKE_THE_ENGINE_FAIL}
             until [ -e {go} ]; do sleep 0.02; done
             echo after the fault"
        ))
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    viewer.types(agent, "\n");
    wait_until("the fault", || failures_in_the_log(&world) == 1);
    world.holds("go");
    viewer.until_it_shows(agent, "after the fault");
    viewer.until_it_ended(agent);
    assert_eq!(viewer.starts(agent), Outcome::Accepted);
    viewer.until_it_shows(agent, "ready");
    let mut engines = viewer
        .screens_of(agent)
        .iter()
        .map(|screen| screen.sequence.engine)
        .collect::<Vec<_>>();
    engines.dedup();
    assert_eq!(engines.len(), 3, "{engines:?}");
}

#[test]
fn the_title_and_the_records_go_with_the_engine_that_failed() {
    let world = World::named("records-gone");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines(&format!(
        "printf '\\033]2;at work\\007\\033]7501;state=working\\033\\\\'
         read line
         echo {WORDS_THAT_MAKE_THE_ENGINE_FAIL}
         exec cat"
    ));
    viewer.until("the report", |viewer| {
        viewer.terminals.get(&tab.agent).is_some_and(|told| {
            told.title.is_some()
                && told
                    .records
                    .iter()
                    .any(|record| record.status == Status::Working)
        })
    });
    viewer.forgets();
    viewer.types(tab.agent, "\n");
    viewer.until("a terminal without a report", |viewer| {
        viewer.got.iter().any(|message| {
            matches!(message, FromHolder::Terminal(told)
                if told.number == tab.agent && told.title.is_none() && told.records.is_empty())
        })
    });
    wait_until("the fault", || failures_in_the_log(&world) >= 1);
    assert_eq!(failures_in_the_log(&world), 1);
}

#[test]
fn a_fault_in_one_engine_touches_no_other_terminal() {
    let world = World::named("one-of-two");
    let mut viewer = world.viewer();
    let file = world.path("signals");
    let failing = viewer.opens_lines(&format!(
        "trap 'echo drawn >> {file}' WINCH
         echo before the fault
         read line
         echo {WORDS_THAT_MAKE_THE_ENGINE_FAIL}
         until [ -s {file} ]; do sleep 0.02; done
         echo after the fault
         while :; do sleep 0.02; done"
    ));
    let other = viewer.opens_lines(
        "n=0; while [ $n -lt 40 ]; do echo \"row $n\"; n=$((n+1)); done; echo untouched; exec cat",
    );
    let programs = world.programs_that_ran();
    viewer.shows(&[failing.agent, other.agent]);
    viewer.until_it_shows(failing.agent, "before the fault");
    viewer.until_it_shows(other.agent, "untouched");
    let untouched = viewer.picture(other.agent).clone();
    let history = history_of(&mut viewer, other.agent);
    assert_eq!(history.first().map(String::as_str), Some("row 0"));
    viewer.types(failing.agent, "\n");
    viewer.until_it_shows(failing.agent, "after the fault");
    let picture = viewer.picture(failing.agent).clone();
    assert!(!picture.text().contains("before the fault"));
    assert_eq!(picture.first_row(), 0);
    assert_eq!(world.file("signals"), "drawn\n");
    assert!(programs.iter().all(|program| is_there(*program)));
    assert_eq!(world.programs_that_ran(), programs);
    viewer.shows(&[other.agent]);
    viewer.ping();
    assert_eq!(viewer.picture(other.agent), &untouched);
    assert_eq!(history_of(&mut viewer, other.agent), history);
}
