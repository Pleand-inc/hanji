#![cfg(test)]

use hanji_protocol::answer::Outcome;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::tabs::TabChange;
use hanji_protocol::terminal::{End, State};

use crate::connections::{begins_to_read_wide_rows, viewer_that_showed_wide_rows};
use crate::viewer::{Viewer, room};
use crate::world::{World, wait_until};

const LINES_THAT_PRINT_MUCH_AT_A_KEY: &str = "stty -echo; echo ready; read line; yes a line of much output | head -c 20000000; \
     echo the last line; exec cat";

fn viewer_of_a_program_that_waits(world: &World) -> (Viewer, TerminalNumber) {
    let mut viewer = world.viewer();
    let agent = viewer.opens_lines(LINES_THAT_PRINT_MUCH_AT_A_KEY).agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    viewer.ping();
    (viewer, agent)
}

#[test]
fn a_viewer_that_stops_taking_gets_two_screens_and_then_the_present_one() {
    let world = World::named("two-screens");
    let (mut viewer, agent) = viewer_of_a_program_that_waits(&world);
    let mut other = world.viewer();
    other.shows(&[agent]);
    viewer.takes_its_screens = false;
    viewer.forgets();
    viewer.types(agent, "\n");
    other.until_it_shows(agent, "the last line");
    other.ping();
    viewer.ping();
    assert_eq!(viewer.screens_of(agent).len(), 2);
    assert!(!viewer.picture(agent).text().contains("the last line"));
    viewer.takes_its_screens = true;
    viewer.forgets();
    viewer.takes(agent);
    viewer.until_it_shows(agent, "the last line");
    viewer.ping();
    assert_eq!(viewer.screens_of(agent).len(), 1);
    assert_eq!(viewer.picture(agent), other.picture(agent));
}

#[test]
fn a_viewer_that_falls_behind_stops_neither_the_program_nor_another_viewer() {
    let world = World::named("one-behind");
    let mut behind = world.viewer();
    let agent = behind.opens_lines("exec cat").agent;
    behind.takes_its_screens = false;
    behind.shows(&[agent]);
    let mut other = world.viewer();
    other.shows(&[agent]);
    for change in 0..20 {
        let line = format!("change {change} is shown");
        other.types(agent, &format!("{line}\n"));
        other.until_it_shows(agent, &line);
    }
    behind.ping();
    assert!(behind.screens_of(agent).len() <= 2);
}

#[test]
fn a_viewer_for_which_nothing_more_fits_gets_every_change_and_answer_later() {
    let world = World::named("nothing-fits");
    let (mut viewer, wide) = viewer_that_showed_wide_rows(&world);
    let lines = "while :; do echo prints without end; done";
    let printing = (0..7)
        .map(|_| viewer.opens_lines(lines).agent)
        .collect::<Vec<_>>();
    viewer.shows(&[&[wide], printing.as_slice()].concat());
    let requests = begins_to_read_wide_rows(&mut viewer, (wide, 128));
    let mut other = world.viewer();
    let new = other.opens_lines("exec cat").number;
    let ended = other.opens_lines("exit 3").agent;
    other.until_it_ended(ended);
    for terminal in &printing {
        other.shows(&[*terminal]);
        let first = other.picture_after_it_is_shown(*terminal);
        other.until("more output", |viewer| {
            viewer.picture(*terminal).first_row() > first
        });
    }
    for request in requests {
        assert!(viewer.history_of(request).is_ok());
    }
    assert_eq!(viewer.tab(new).number, new);
    assert_eq!(viewer.state_of(ended), Some(State::Ended(End::Status(3))));
}

#[test]
fn a_program_that_rings_and_changes_its_title_without_end_leaves_one_of_each() {
    let world = World::named("rings");
    let mut viewer = world.viewer();
    let (mut silent, wide) = viewer_that_showed_wide_rows(&world);
    let requests = begins_to_read_wide_rows(&mut silent, (wide, 60));
    viewer.ping();
    let agent = viewer
        .opens_lines(
            "awk 'BEGIN { for (n = 1; n <= 100000; n++) printf \"\\007\\033]2;title %d\\007\", n }'
             exec cat",
        )
        .agent;
    let last = Some("title 100000");
    viewer.until("the last title", |viewer| {
        viewer.terminals[&agent].title.as_deref() == last
    });
    silent.forgets();
    for request in requests {
        silent.history_of(request).unwrap();
    }
    silent.until("the last title", |viewer| {
        viewer
            .terminals
            .get(&agent)
            .is_some_and(|told| told.title.as_deref() == last)
    });
    silent.ping();
    let bells = silent
        .got
        .iter()
        .filter(|message| **message == hanji_protocol::holder::FromHolder::Bell(agent))
        .count();
    assert_eq!(bells, 1);
}

#[test]
fn a_program_prints_much_while_nobody_is_attached() {
    let world = World::named("nobody");
    let agent = world
        .viewer()
        .opens_lines(&format!(
            "n=0; while [ $n -lt 100 ]
             do yes a line of much output | head -c 1000000; n=$((n+1)); echo $n >> {}; done; echo the last line",
            world.path("megabytes")
        ))
        .agent;
    for megabyte in 1..=100 {
        world.wait_for_the_file("megabytes", &format!("{megabyte}\n"));
    }
    wait_until("the end of the program", || {
        world.log().iter().any(|line| line.kind == "program-ended")
    });
    let mut viewer = world.viewer();
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "the last line");
}

#[test]
fn an_answer_goes_before_the_rest_of_a_large_screen() {
    let world = World::named("large-screen");
    let mut other = world.viewer();
    let first = other.opens_lines("exec cat").number;
    let large = room(1_000, 200);
    let lines = "head -c 198000 /dev/zero | tr '\\0' x; printf 'the end'; exec cat";
    let wide = other.opens_lines_in(large, lines);
    other.shows_in(large, &[wide.agent]);
    other.until_it_shows(wide.agent, "the end");
    let mut viewer = world.viewer();
    viewer.shows_in(large, &[wide.agent]);
    viewer.until("the first part of the screen", |viewer| {
        !viewer.screens_of(wide.agent).is_empty()
    });
    assert!(viewer.screens_of(wide.agent)[0].more_follows);
    other.changes(TabChange::Move {
        tab: wide.number,
        place_from_1: 1,
    });
    let request = viewer.begins_to_change(TabChange::Name {
        tab: first,
        name: "renamed".to_owned(),
    });
    assert_eq!(viewer.outcome_of(request), Outcome::Accepted);
    assert_eq!(viewer.tabs[0].number, wide.number);
    assert_eq!(viewer.tab(first).name, "renamed");
    assert!(viewer.screens_of(wide.agent).last().unwrap().more_follows);
}
