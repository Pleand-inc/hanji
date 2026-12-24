#![cfg(test)]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::thread;
use std::time::Duration;

use hanji_protocol::closing::Reason;
use hanji_protocol::tabs::TabChange;
use hanji_protocol::viewer::{FromViewer, Input, InputSource};
use rustix::process::Signal;

use crate::newer::{
    asks_for_a_handover, begins_to_count, count_of, counted_without_a_gap, is_refused_with,
    lies_ready, lies_ready_and_acts, place_of_the_next, quiet_program, takes_over,
    text_in_its_place, wait_for_the_step, world_started_from_its_place,
    world_with_a_state_larger_than_its_disk,
};
use crate::plan::{NO_MEMORY_FOR_A_STATE, NO_MEMORY_IN_A_TRIAL, NO_STATE_GETS_WRITTEN};
use crate::viewer::Viewer;
use crate::world::{
    HandoverStep, World, is_there, send_signal, wait_until, wait_until_it_is_gone, write_program,
};

const ENDS_BY_A_SIGNAL: &str = "kill -KILL $$";
const LONGER_THAN_A_HANDOVER: Duration = Duration::from_secs(11);
const UNTIL_A_KILL: Duration = Duration::from_secs(6);

fn goes_on(world: &World, viewer: &mut Viewer) {
    viewer.ping();
    assert!(world.programs_that_ran().into_iter().all(is_there));
    assert_eq!(count_of(&HandoverStep::PlaceGivenUp, world), 0);
}

fn world_with_a_program(name: &str) -> (World, Viewer) {
    let world = World::named(name);
    let mut viewer = world.viewer();
    viewer.opens_lines("exec cat");
    (world, viewer)
}

fn process_in(world: &World, file: &str) -> i32 {
    world.wait_for_the_file(file, "\n");
    world.file(file).trim().parse().unwrap()
}

#[test]
fn a_trial_that_ends_by_a_signal_touches_nothing() {
    let world = World::named("trial-failed");
    let mut viewer = world.viewer();
    let quiet = quiet_program(&world, &mut viewer);
    let counts = begins_to_count(&world, &mut viewer);
    viewer.shows(&[quiet, counts]);
    let file = world.path("trial");
    lies_ready_and_acts(
        &world,
        &format!("echo $$ > {file}; {ENDS_BY_A_SIGNAL}"),
        ":",
    );
    is_refused_with(&world, Reason::TrialFailed);
    assert!(!is_there(process_in(&world, "trial")));
    goes_on(&world, &mut viewer);
    counted_without_a_gap(&world, &mut viewer, counts);
    assert_eq!(world.file("quiet"), "");
}

#[test]
fn a_trial_leaves_no_process_that_it_started() {
    let (world, mut viewer) = world_with_a_program("trial-child");
    let file = world.path("child");
    lies_ready_and_acts(
        &world,
        &format!("sleep 600 & echo $! > {file}; {ENDS_BY_A_SIGNAL}"),
        ":",
    );
    is_refused_with(&world, Reason::TrialFailed);
    wait_until_it_is_gone(process_in(&world, "child"));
    goes_on(&world, &mut viewer);
}

#[test]
fn a_new_version_that_is_not_there_or_cannot_be_run_is_missing() {
    let (world, mut viewer) = world_with_a_program("missing");
    is_refused_with(&world, Reason::NewVersionMissing);
    write_program(&place_of_the_next(&world), "#!/bin/sh\nexit 0\n");
    fs::set_permissions(place_of_the_next(&world), Permissions::from_mode(0o600)).unwrap();
    is_refused_with(&world, Reason::NewVersionMissing);
    goes_on(&world, &mut viewer);
}

#[test]
fn a_new_version_that_does_not_know_the_form_of_the_state_is_refused() {
    let (world, mut viewer) = world_with_a_program("not-read");
    lies_ready_and_acts(&world, "echo state-not-read; exit 0", ":");
    is_refused_with(&world, Reason::StateNotRead);
    goes_on(&world, &mut viewer);
}

#[test]
fn a_state_that_finds_no_place_on_the_disk_is_not_written() {
    let (world, mut viewer) = world_with_a_program("not-written");
    lies_ready(&world);
    fs::set_permissions(&world.plan.folder, Permissions::from_mode(0o500)).unwrap();
    is_refused_with(&world, Reason::StateNotWritten);
    fs::set_permissions(&world.plan.folder, Permissions::from_mode(0o700)).unwrap();
    goes_on(&world, &mut viewer);
}

#[test]
fn a_state_whose_disk_is_full_before_its_end_is_not_written() {
    let (world, mut viewer) = world_with_a_state_larger_than_its_disk("disk-full");
    let agent = viewer.tabs[0].agent;
    lies_ready(&world);
    is_refused_with(&world, Reason::StateNotWritten);
    goes_on(&world, &mut viewer);
    viewer.shows(&[agent]);
    viewer.types(agent, "goes on");
    viewer.until_it_shows(agent, "goes on");
}

#[test]
fn a_state_that_gets_no_memory_is_not_handed_over() {
    let (world, mut viewer) = world_with_a_program("state-no-memory");
    viewer.opens_lines("exec cat");
    viewer.opens_lines("exec cat");
    lies_ready(&world);
    world.holds(NO_MEMORY_FOR_A_STATE);
    is_refused_with(&world, Reason::NoMemory);
    goes_on(&world, &mut viewer);
}

#[test]
fn a_state_that_gets_no_memory_in_its_trial_is_not_handed_over() {
    let (world, mut viewer) = world_with_a_program("trial-no-memory");
    viewer.opens_lines("exec cat");
    viewer.opens_lines("exec cat");
    lies_ready(&world);
    world.holds(NO_MEMORY_IN_A_TRIAL);
    is_refused_with(&world, Reason::NoMemory);
    assert_eq!(count_of(&HandoverStep::StateWritten, &world), 1);
    goes_on(&world, &mut viewer);
}

#[test]
fn a_request_waits_for_the_end_of_a_closed_program() {
    let mut world = World::named("closed-program");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("trap '' HUP; echo ready; while :; do sleep 0.02; done");
    viewer.shows(&[tab.agent]);
    viewer.until_it_shows(tab.agent, "ready");
    let program = world.programs_that_ran()[0];
    viewer.changes(TabChange::Close {
        tab: tab.number,
        is_confirmed: true,
    });
    lies_ready(&world);
    is_refused_with(&world, Reason::Busy);
    assert!(is_there(program));
    world.time_passes(UNTIL_A_KILL);
    wait_until_it_is_gone(program);
    viewer.ping();
    takes_over(&world);
}

#[test]
fn a_request_during_a_start_or_another_handover_is_refused() {
    let world = World::planned("busy");
    let go = world.path("go");
    fs::write(
        world.home().join(".zshrc"),
        format!("until [ -e {go} ]; do sleep 0.02; done\n"),
    )
    .unwrap();
    let mut world = world;
    world.start();
    let mut viewer = world.viewer();
    let request = viewer.begins_to_open(crate::viewer::opening(&["/bin/cat"]));
    lies_ready_and_acts(
        &world,
        &format!("until [ -e {} ]; do sleep 0.02; done", world.path("tried")),
        ":",
    );
    is_refused_with(&world, Reason::Busy);
    world.holds("go");
    viewer.tab_of(request);
    let mut first = asks_for_a_handover(&world);
    wait_for_the_step(&world, &HandoverStep::StateWritten);
    is_refused_with(&world, Reason::Busy);
    world.holds("tried");
    assert_eq!(first.until_it_is_closed(), Some(Reason::HandedOver));
}

#[test]
fn a_trial_that_does_not_answer_ends_with_the_time_and_no_gap_in_the_output() {
    let mut world = World::named("no-answer");
    let mut viewer = world.viewer();
    let counts = begins_to_count(&world, &mut viewer);
    let file = world.path("trial");
    lies_ready_and_acts(&world, &format!("echo $$ >> {file}; exec sleep 600"), ":");
    let mut asker = asks_for_a_handover(&world);
    let trial = process_in(&world, "trial");
    world.time_passes(Duration::from_secs(9));
    thread::sleep(Duration::from_millis(100));
    assert!(is_there(trial));
    let timed_out = HandoverStep::Refused("handover-timed-out".to_owned());
    assert_eq!(count_of(&timed_out, &world), 0);
    world.time_passes(Duration::from_secs(1));
    assert_eq!(asker.until_it_is_closed(), Some(Reason::HandoverTimedOut));
    wait_for_the_step(&world, &timed_out);
    assert_eq!(count_of(&timed_out, &world), 1);
    wait_until_it_is_gone(trial);
    world.time_passes(Duration::from_mins(10));
    counted_without_a_gap(&world, &mut viewer, counts);
    assert_eq!(world.file("trial").lines().count(), 1);
}

#[test]
fn a_state_that_takes_too_long_to_write_is_not_tried() {
    let (mut world, mut viewer) = world_with_a_program("slow-writing");
    let file = world.path("trial");
    lies_ready_and_acts(&world, &format!("echo tried > {file}"), ":");
    world.holds(NO_STATE_GETS_WRITTEN);
    let mut asker = asks_for_a_handover(&world);
    wait_for_the_step(&world, &HandoverStep::Asked);
    world.time_passes(LONGER_THAN_A_HANDOVER);
    world.holds_no_more(NO_STATE_GETS_WRITTEN);
    assert_eq!(asker.until_it_is_closed(), Some(Reason::HandoverTimedOut));
    goes_on(&world, &mut viewer);
    assert_eq!(world.file("trial"), "");
}

#[test]
fn a_message_after_the_request_for_a_handover_is_malformed() {
    let world = World::named("after-the-request");
    let mut viewer = world.viewer();
    let agent = viewer.opens_lines("exec cat").agent;
    let tried = world.path("tried");
    lies_ready_and_acts(
        &world,
        &format!("until [ -e {tried} ]; do sleep 0.02; done; {ENDS_BY_A_SIGNAL}"),
        ":",
    );
    let mut asker = asks_for_a_handover(&world);
    wait_for_the_step(&world, &HandoverStep::StateWritten);
    asker.send(&FromViewer::Input(Input {
        terminal: agent,
        source: InputSource::Typed,
        known_refusals_with_input_full: 0,
        bytes: b"from the asker".to_vec(),
    }));
    assert_eq!(asker.until_it_is_closed(), Some(Reason::MessageMalformed));
    world.holds("tried");
    wait_until("the end of the handover", || {
        count_of(&HandoverStep::Refused("trial-failed".to_owned()), &world) > 0
    });
    viewer.shows(&[agent]);
    viewer.types(agent, "from the viewer");
    viewer.until_it_shows(agent, "from the viewer");
    assert!(!viewer.picture(agent).text().contains("from the asker"));
}

#[test]
fn the_version_in_its_place_is_the_old_one_while_a_new_one_lies_ready_untried() {
    let mut world = world_started_from_its_place("place-untried");
    let before = text_in_its_place(&world);
    let tried = world.path("tried");
    lies_ready_and_acts(&world, &format!("echo tried > {tried}"), ":");
    world.viewer().ping();
    world.kill();
    assert_eq!(text_in_its_place(&world), before);
    world.start();
    world.viewer().ping();
    assert_eq!(text_in_its_place(&world), before);
    assert_eq!(world.file("tried"), "");
}

#[test]
fn the_version_in_its_place_is_the_old_one_after_a_failed_trial() {
    let mut world = world_started_from_its_place("place-after-trial");
    let before = text_in_its_place(&world);
    lies_ready_and_acts(&world, ENDS_BY_A_SIGNAL, ":");
    is_refused_with(&world, Reason::TrialFailed);
    world.kill();
    assert_eq!(text_in_its_place(&world), before);
    world.start();
    world.viewer().ping();
}

#[test]
fn the_version_in_its_place_is_the_old_one_while_a_trial_goes_on() {
    let mut world = world_started_from_its_place("place-in-trial");
    let before = text_in_its_place(&world);
    let file = world.path("trial");
    lies_ready_and_acts(&world, &format!("echo $$ > {file}; exec sleep 600"), ":");
    let _asker = asks_for_a_handover(&world);
    let trial = process_in(&world, "trial");
    world.kill();
    send_signal(trial, Signal::KILL);
    assert_eq!(text_in_its_place(&world), before);
    world.start();
    world.viewer().ping();
}
