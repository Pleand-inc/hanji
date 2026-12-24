#![cfg(test)]

use std::time::{Duration, Instant};

use crate::plan::IS_OPEN_TO_OTHERS;
use crate::world::{World, wait_until, write_program};

const PROGRAM_IN_PLACE_OF_CAFFEINATE: &str = "#!/bin/sh
echo \"$1 $2 $3\" >> \"${0%/*}/kept\"
trap 'echo \"$1 ended\" >> \"${0%/*}/kept\"; exit 0' TERM
while kill -0 \"$3\" 2>/dev/null; do sleep 0.02; done
echo \"$1 ended\" >> \"${0%/*}/kept\"
";
const LONGEST_END: Duration = Duration::from_secs(1);

fn world_with_a_keeper(name: &str) -> World {
    let mut world = World::planned(name);
    write_program(&world.plan.caffeinate, PROGRAM_IN_PLACE_OF_CAFFEINATE);
    world.start();
    world
}

fn line_of(want: &str, world: &World) -> String {
    format!("{want} -w {}\n", world.holder())
}

fn ends_within_a_second(world: &World, want: &str) {
    let began = Instant::now();
    world.wait_for_the_file("kept", &format!("{want} ended"));
    assert!(began.elapsed() < LONGEST_END);
}

#[test]
fn two_devices_keep_the_mac_awake_with_one_program_until_the_last_leaves() {
    let world = world_with_a_keeper("devices");
    let mut own = world.viewer();
    let first = world.device();
    let mut second = world.device();
    world.wait_for_the_file("kept", &line_of("-i", &world));
    drop(first);
    wait_until("a viewer that left", || {
        world.log().iter().any(|line| line.kind == "viewer-left")
    });
    second.ping();
    assert_eq!(world.file("kept"), line_of("-i", &world));
    drop(second);
    ends_within_a_second(&world, "-i");
    own.ping();
}

#[test]
fn a_viewer_of_this_computer_keeps_nothing_awake() {
    let world = world_with_a_keeper("own");
    world.viewer().ping();
    assert_eq!(world.file("kept"), "");
}

#[test]
fn the_program_ends_with_a_holder_that_was_killed() {
    let mut world = world_with_a_keeper("killed-awake");
    let _device = world.device();
    world.wait_for_the_file("kept", &line_of("-i", &world));
    world.kill();
    ends_within_a_second(&world, "-i");
}

#[test]
fn a_device_is_served_when_the_program_cannot_be_run() {
    let world = World::named("no-keeper");
    world.device().ping();
    world.wait_for_the_log("caffeinate-not-started", |line| {
        line.kind == "caffeinate-not-started"
    });
}

#[test]
fn being_open_to_other_devices_keeps_the_mac_awake_until_it_is_turned_off() {
    let world = world_with_a_keeper("open-to-others");
    world.holds(IS_OPEN_TO_OTHERS);
    world.wait_for_the_file("kept", &line_of("-s", &world));
    world.holds_no_more(IS_OPEN_TO_OTHERS);
    ends_within_a_second(&world, "-s");
}
