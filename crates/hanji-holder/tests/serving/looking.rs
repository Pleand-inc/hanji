#![cfg(test)]

use std::time::Duration;

use hanji_protocol::numbers::TabNumber;
use hanji_protocol::terminal::Status;

use crate::viewer::Viewer;
use crate::world::{World, wait_until};

const HALF_A_SECOND: Duration = Duration::from_millis(500);
const TEN_SECONDS: Duration = Duration::from_secs(10);
const A_LOOK: Duration = Duration::from_millis(300);

fn done_that_was_not_seen(world: &World) -> (Viewer, TabNumber) {
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("printf '\\033]7501;state=done\\033\\\\'; exec cat");
    viewer.until_it_reports(tab.agent, Status::Done);
    viewer.ping();
    assert!(!viewer.tab(tab.number).last_report_was_seen);
    (viewer, tab.number)
}

fn is_seen_after(world: &mut World, viewer: &mut Viewer, time: (Duration, TabNumber)) -> bool {
    world.time_passes(time.0);
    world.viewer().ping();
    viewer.ping();
    viewer.tab(time.1).last_report_was_seen
}

#[test]
fn a_report_that_somebody_goes_on_looking_at_is_seen() {
    let mut world = World::named("looks");
    let (mut viewer, tab) = done_that_was_not_seen(&world);
    let mut other = world.viewer();
    viewer.looks_at(Some(tab), true);
    viewer.ping();
    world.time_passes(Duration::from_secs(1));
    for viewer in [&mut viewer, &mut other] {
        viewer.until("a list with the report as seen", |viewer| {
            viewer.tab(tab).last_report_was_seen
        });
    }
}

#[test]
fn another_viewer_that_goes_from_tab_to_tab_does_not_stop_the_time() {
    let mut world = World::named("wanders");
    let (mut viewer, tab) = done_that_was_not_seen(&world);
    let others = [
        viewer.opens_lines("exec cat").number,
        viewer.opens_lines("exec cat").number,
    ];
    let mut wanderer = world.viewer();
    viewer.looks_at(Some(tab), true);
    viewer.ping();
    for look in 0..4 {
        wanderer.looks_at(Some(others[look % 2]), true);
        wanderer.ping();
        world.time_passes(A_LOOK);
    }
    viewer.until("a list with the report as seen", |viewer| {
        viewer.tab(tab).last_report_was_seen
    });
}

#[test]
fn a_viewer_that_left_looks_at_nothing() {
    let mut world = World::named("left-early");
    let (mut viewer, tab) = done_that_was_not_seen(&world);
    let mut looker = world.viewer();
    looker.looks_at(Some(tab), true);
    looker.ping();
    let left = |world: &World| {
        let log = world.log();
        log.iter().filter(|line| line.kind == "viewer-left").count()
    };
    let before = left(&world);
    assert!(!is_seen_after(
        &mut world,
        &mut viewer,
        (HALF_A_SECOND, tab)
    ));
    drop(looker);
    wait_until("a viewer that left", || left(&world) >= before + 2);
    assert!(!is_seen_after(&mut world, &mut viewer, (TEN_SECONDS, tab)));
}

#[test]
fn a_report_that_came_while_the_window_was_not_in_front_is_seen_after_the_return() {
    let mut world = World::named("away");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("read -r line; printf '\\033]7501;state=done\\033\\\\'; exec cat");
    viewer.looks_at(Some(tab.number), true);
    viewer.looks_at(Some(tab.number), false);
    viewer.types(tab.agent, "go on\n");
    viewer.until_it_reports(tab.agent, Status::Done);
    let tab = tab.number;
    assert!(!is_seen_after(&mut world, &mut viewer, (TEN_SECONDS, tab)));
    viewer.looks_at(Some(tab), true);
    viewer.ping();
    assert!(!is_seen_after(
        &mut world,
        &mut viewer,
        (HALF_A_SECOND, tab)
    ));
    world.time_passes(HALF_A_SECOND);
    viewer.until("a list with the report as seen", |viewer| {
        viewer.tab(tab).last_report_was_seen
    });
}

#[test]
fn a_window_that_goes_behind_another_stops_the_time() {
    let mut world = World::named("behind-another");
    let (mut viewer, tab) = done_that_was_not_seen(&world);
    viewer.looks_at(Some(tab), true);
    viewer.ping();
    assert!(!is_seen_after(
        &mut world,
        &mut viewer,
        (HALF_A_SECOND, tab)
    ));
    viewer.looks_at(Some(tab), false);
    viewer.ping();
    assert!(!is_seen_after(&mut world, &mut viewer, (TEN_SECONDS, tab)));
}
