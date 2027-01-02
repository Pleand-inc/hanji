#![cfg(test)]

use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use hanji_protocol::closing::Reason;
use hanji_protocol::terminal::State;

use crate::newer::{
    asks_for_a_handover, count_of, is_refused_with, lies_ready, lies_ready_and_acts,
    lies_ready_for, rows_of_all, takes_over, text_in_its_place, wait_for_the_step,
    world_started_from_its_place,
};
use crate::plan::{
    SHARED_PART_GETS_DAMAGED, TITLE_OF_A_SCREEN_THAT_GETS_DAMAGED,
    TITLE_OF_A_SCREEN_THAT_GETS_NO_MEMORY, TITLE_OF_A_SCREEN_THAT_IS_READ_SLOWLY,
};
use crate::viewer::Viewer;
use crate::world::{HandoverStep, World, is_there, wait_until, wait_until_it_is_gone};

const LONGEST_WAY_BACK: Duration = Duration::from_secs(20);
const LONGEST_WAY_WITH_A_SLOW_SCREEN: Duration = Duration::from_secs(15);

fn opens_three(viewer: &mut Viewer) {
    for _ in 0..3 {
        viewer.opens_lines("exec cat");
    }
    viewer.ping();
}

fn starts_the_next_holder_once_the_system_freed_the_place(world: &mut World) {
    let lock = File::open(world.plan.folder.join("holder.lock")).unwrap();
    wait_until("a place that nobody holds", || {
        UnixStream::connect(world.socket()).is_err() && lock.try_lock().is_ok()
    });
    drop(lock);
    world.start();
}

fn has_three_tabs_that_do_not_run(world: &World) {
    let viewer = world.viewer();
    assert_eq!(viewer.tabs.len(), 3);
    for tab in &viewer.tabs {
        assert_eq!(viewer.state_of(tab.agent), Some(State::NotStarted));
    }
}

fn goes_on_without_the_screen(name: &str, (lost, title): (usize, &str)) {
    let world = World::named(name);
    let mut viewer = world.viewer();
    let drawn = world.path("drawn");
    let lines = |title: &str| {
        format!(
            "trap 'echo {title} >> {drawn}; echo drawn anew' WINCH
             printf '\\033]2;{title}\\007'
             n=0; while [ $n -lt 50 ]; do echo \"row $n\"; n=$((n+1)); done
             while :; do sleep 0.02; done"
        )
    };
    let mut titles = ["first", "second", "third"];
    titles[lost] = title;
    let agents = titles.map(|title| viewer.opens_lines(&lines(title)).agent);
    viewer.shows(&agents);
    for agent in agents {
        viewer.until_it_shows(agent, "row 49");
    }
    viewer.ping();
    let before = agents.map(|agent| rows_of_all(&mut viewer, agent));
    lies_ready(&world);
    let asked = Instant::now();
    takes_over(&world);
    let mut later = world.viewer();
    assert!(asked.elapsed() < LONGEST_WAY_WITH_A_SLOW_SCREEN);
    later.shows(&agents);
    later.until_it_shows(agents[lost], "drawn anew");
    for place in (0..agents.len()).filter(|place| *place != lost) {
        later.until_it_shows(agents[place], "row 49");
        assert_eq!(rows_of_all(&mut later, agents[place]), before[place]);
    }
    assert!(
        rows_of_all(&mut later, agents[lost])
            .iter()
            .all(|row| ["", "drawn anew"].contains(&row.as_str()))
    );
    assert!(world.file("drawn").lines().all(|drawn| drawn == title));
    assert_eq!(count_of(&HandoverStep::ScreenLost, &world), 1);
    assert!(world.programs_that_ran().into_iter().all(is_there));
}

#[test]
fn a_new_version_that_ends_after_its_start_leaves_the_tabs_to_the_next_holder() {
    let mut world = world_started_from_its_place("ends-in-place");
    opens_three(&mut world.viewer());
    let programs = world.programs_that_ran();
    lies_ready_and_acts(&world, ":", "kill -KILL $$");
    let asked = Instant::now();
    is_refused_with(&world, Reason::HandedOver);
    assert!(!world.wait_for_the_end().success());
    for program in programs {
        wait_until_it_is_gone(program);
    }
    starts_the_next_holder_once_the_system_freed_the_place(&mut world);
    has_three_tabs_that_do_not_run(&world);
    assert!(asked.elapsed() < LONGEST_WAY_BACK);
}

#[test]
fn a_new_version_ends_when_what_all_terminals_share_is_damaged() {
    let mut world = world_started_from_its_place("shared-damaged");
    opens_three(&mut world.viewer());
    lies_ready(&world);
    world.holds(SHARED_PART_GETS_DAMAGED);
    is_refused_with(&world, Reason::HandedOver);
    let status = world.wait_for_the_end();
    assert!(status.code().is_some_and(|status| status != 0));
    assert_eq!(count_of(&HandoverStep::TookOver, &world), 0);
    starts_the_next_holder_once_the_system_freed_the_place(&mut world);
    has_three_tabs_that_do_not_run(&world);
}

#[test]
fn a_new_version_whose_file_is_taken_away_after_its_trial_is_not_started() {
    let world = World::named("taken-away");
    let mut viewer = world.viewer();
    opens_three(&mut viewer);
    lies_ready_and_acts(&world, "rm \"$0\"", ":");
    is_refused_with(&world, Reason::NewVersionMissing);
    wait_for_the_step(&world, &HandoverStep::NewVersionNotStarted);
    world.viewer().ping();
    viewer.ping();
    assert!(world.programs_that_ran().into_iter().all(is_there));
}

#[test]
fn an_old_version_that_got_its_place_back_is_the_one_that_is_started_again() {
    let mut world = world_started_from_its_place("place-back");
    opens_three(&mut world.viewer());
    let before = text_in_its_place(&world);
    let interpreter = world.path("sh");
    symlink("/bin/sh", &interpreter).unwrap();
    lies_ready_for(&world, &interpreter, &format!("rm {interpreter}"));
    let mut asker = asks_for_a_handover(&world);
    assert_eq!(asker.until_it_is_closed(), Some(Reason::HandedOver));
    wait_for_the_step(&world, &HandoverStep::NewVersionNotStarted);
    let mut later = world.viewer();
    let agent = later.tabs[0].agent;
    later.shows(&[agent]);
    later.types(agent, "goes on");
    later.until_it_shows(agent, "goes on");
    assert!(world.programs_that_ran().into_iter().all(is_there));
    world.kill();
    assert_eq!(text_in_its_place(&world), before);
    assert!(!fs::exists(world.plan.folder.join("hanji-holder.last")).unwrap());
    starts_the_next_holder_once_the_system_freed_the_place(&mut world);
    has_three_tabs_that_do_not_run(&world);
}

#[test]
fn a_screen_that_was_damaged_after_the_trial_is_begun_anew() {
    goes_on_without_the_screen("screen-damaged", (0, TITLE_OF_A_SCREEN_THAT_GETS_DAMAGED));
}

#[test]
fn a_screen_that_gets_no_memory_after_the_trial_is_begun_anew() {
    goes_on_without_the_screen("screen-memory", (1, TITLE_OF_A_SCREEN_THAT_GETS_NO_MEMORY));
}

#[test]
fn a_screen_that_is_read_too_slowly_after_the_trial_is_begun_anew() {
    goes_on_without_the_screen("screen-slow", (2, TITLE_OF_A_SCREEN_THAT_IS_READ_SLOWLY));
}
