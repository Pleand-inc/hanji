#![cfg(test)]

use std::os::unix::process::ExitStatusExt;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use hanji_protocol::answer::{Outcome, Records, Refusal};
use hanji_protocol::tabs::{Tab, TabChange};
use rustix::process::{Signal, getpgid};

use crate::newer::a_new_version_takes_over;
use crate::plan::RECORDS_FIND_NO_ROOM;
use crate::viewer::Viewer;
use crate::world::{
    World, is_there, process_numbered, send_signal, wait_until, wait_until_it_is_gone,
};

const LONGEST_WAIT_FOR_A_PROGRAM: Duration = Duration::from_secs(2);
const UNTIL_THE_RECORDS_ARE_TRIED_AGAIN: Duration = Duration::from_secs(10);

fn has_an_ended_tab_whose_next_agent_ignores_the_hang_up(
    world: &World,
    viewer: &mut Viewer,
) -> Tab {
    let (ran, ignores) = (world.path("ran"), world.path("ignores"));
    let tab = viewer.opens_lines(&format!(
        "trap '' HUP
         if [ -e {ran} ]; then
             echo so > {ignores}
             while :; do sleep 0.05; done
         fi
         echo so > {ran}"
    ));
    viewer.until_it_ended(tab.agent);
    tab
}

#[test]
fn an_agent_whose_start_was_just_answered_is_ended_by_the_next_holder() {
    let mut world = World::named("killed-at-the-answer");
    let mut viewer = world.viewer();
    let tab = has_an_ended_tab_whose_next_agent_ignores_the_hang_up(&world, &mut viewer);
    assert_eq!(viewer.starts(tab.agent), Outcome::Accepted);
    world.kill();
    let programs = world.programs_that_ran();
    assert_eq!(programs.len(), 2);
    world.start();
    world.viewer();
    assert!(!is_there(programs[1]));
}

#[test]
fn an_agent_that_no_records_name_runs_on_beside_the_next_holder() {
    let mut world = World::named("started-without-records");
    let mut viewer = world.viewer();
    let tab = has_an_ended_tab_whose_next_agent_ignores_the_hang_up(&world, &mut viewer);
    world.holds(RECORDS_FIND_NO_ROOM);
    assert_eq!(viewer.starts(tab.agent), Outcome::Accepted);
    viewer.until("not-saved", |viewer| viewer.records == [Records::NotSaved]);
    world.wait_for_the_file("ignores", "so");
    let agent = world.programs_that_ran()[1];
    world.kill();
    world.start();
    world.viewer();
    assert!(is_there(agent));
    send_signal(agent, Signal::KILL);
}

#[test]
fn an_agent_whose_start_the_records_named_later_is_ended_by_the_next_holder() {
    let mut world = World::named("saved-after-the-start");
    let mut viewer = world.viewer();
    let tab = has_an_ended_tab_whose_next_agent_ignores_the_hang_up(&world, &mut viewer);
    world.holds(RECORDS_FIND_NO_ROOM);
    assert_eq!(viewer.starts(tab.agent), Outcome::Accepted);
    viewer.until("not-saved", |viewer| viewer.records == [Records::NotSaved]);
    world.wait_for_the_file("ignores", "so");
    let agent = world.programs_that_ran()[1];
    world.holds_no_more(RECORDS_FIND_NO_ROOM);
    world.time_passes(UNTIL_THE_RECORDS_ARE_TRIED_AGAIN);
    viewer.until("saved", |viewer| {
        viewer.records == [Records::NotSaved, Records::Saved]
    });
    world.kill();
    assert!(is_there(agent));
    world.start();
    world.viewer();
    assert!(!is_there(agent));
}

#[test]
fn a_program_in_a_group_of_its_own_runs_on_when_the_next_holder_ends_the_agent() {
    let mut world = World::named("another-group");
    let mut viewer = world.viewer();
    let sleeper = world.path("sleeper");
    viewer.opens_lines(&format!(
        "trap '' HUP
         /usr/bin/perl -e 'setpgrp; exec \"/bin/sleep\", \"1000\"' &
         echo $! > {sleeper}
         while :; do sleep 0.05; done"
    ));
    world.wait_for_the_file("sleeper", "\n");
    let sleeper: i32 = world.file("sleeper").trim().parse().unwrap();
    let agent = world.programs_that_ran()[0];
    wait_until("a group of its own", || {
        getpgid(Some(process_numbered(sleeper))) == Ok(process_numbered(sleeper))
    });
    world.kill();
    assert!(is_there(agent) && is_there(sleeper));
    world.start();
    world.viewer();
    assert!(!is_there(agent));
    assert!(is_there(sleeper));
    send_signal(sleeper, Signal::KILL);
}

#[test]
fn a_program_beside_an_agent_that_ignores_the_hang_up_as_it_does_is_ended_with_it() {
    let mut world = World::named("both-ignore");
    let mut viewer = world.viewer();
    let sleeper = world.path("sleeper");
    viewer.opens_lines(&format!(
        "trap '' HUP
         sh -c 'echo $$ > {sleeper}; exec sleep 1000' &
         while :; do sleep 0.05; done"
    ));
    world.wait_for_the_file("sleeper", "\n");
    let sleeper = world.file("sleeper").trim().parse().unwrap();
    let agent = world.programs_that_ran()[0];
    world.kill();
    assert!(is_there(agent) && is_there(sleeper));
    world.start();
    world.viewer();
    assert!(!is_there(agent) && !is_there(sleeper));
}

fn start_told_by_the_system(process: u32) -> String {
    let told = Command::new("/bin/ps")
        .args(["-o", "lstart=", "-p", &process.to_string()])
        .env_clear()
        .envs([("LC_ALL", "C"), ("TZ", "UTC0")])
        .output()
        .unwrap();
    String::from_utf8(told.stdout).unwrap().trim().to_owned()
}

fn world_whose_last_agent_stays_after_a_kill_until_the_test_takes_its_end(
    name: &str,
) -> (World, Tab, Child) {
    let mut world = World::named(name);
    let tab = world.viewer().opens_lines("exec cat");
    let its_agent = format!("\"agent_of\": {}", tab.number.0);
    let records = world.file("held/records.json");
    assert!(records.contains(&its_agent), "{records}");
    world.end();
    let agent = Command::new("/bin/sleep").arg("1000").spawn().unwrap();
    let process = agent.id();
    world.adds_to_the_programs_in_the_records(&format!(
        "{{\"process\":{process},\"started\":\"{}\",\"agent_of\":{}}}",
        start_told_by_the_system(process),
        tab.number.0
    ));
    (world, tab, agent)
}

#[test]
fn a_tab_whose_agent_a_kill_does_not_end_starts_no_other_until_it_has_ended() {
    let (mut world, tab, mut agent) =
        world_whose_last_agent_stays_after_a_kill_until_the_test_takes_its_end("stays");
    let began = Instant::now();
    world.start();
    let mut viewer = world.viewer();
    let waited = began.elapsed();
    assert!(waited >= LONGEST_WAIT_FOR_A_PROGRAM, "{waited:?}");
    assert!(waited < 5 * LONGEST_WAIT_FOR_A_PROGRAM, "{waited:?}");
    assert_eq!(
        viewer.starts(tab.agent),
        Outcome::Refused(Refusal::AlreadyRunning)
    );
    assert_eq!(world.programs_that_ran().len(), 1);
    assert_eq!(agent.wait().unwrap().signal(), Some(9));
    assert_eq!(viewer.starts(tab.agent), Outcome::Accepted);
}

#[test]
fn an_agent_that_a_kill_does_not_end_is_known_to_each_holder_after_the_next() {
    let (mut world, tab, mut agent) =
        world_whose_last_agent_stays_after_a_kill_until_the_test_takes_its_end("stays-long");
    world.start();
    a_new_version_takes_over(&world);
    let mut viewer = world.viewer();
    let refused = Outcome::Refused(Refusal::AlreadyRunning);
    assert_eq!(viewer.starts(tab.agent), refused);
    viewer.changes(TabChange::Name {
        tab: tab.number,
        name: "renamed".to_owned(),
    });
    world.kill();
    world.start();
    assert_eq!(world.viewer().starts(tab.agent), refused);
    agent.wait().unwrap();
    world.wait_for_the_file("held/records.json", "\"programs\": []");
}

fn lines_of_an_agent_beside_a_process_whose_end_nobody_takes(keeper: &str) -> String {
    format!(
        "[ -e {keeper} ] && exec cat
         trap '' HUP
         /usr/bin/perl -e '
             fork || exec \"/bin/sleep\", \"1000\";
             setpgrp;
             open my $file, \">\", \"{keeper}\";
             print $file \"$$\\n\";
             close $file;
             sleep 1000;
         ' &
         while :; do sleep 0.05; done"
    )
}

#[test]
fn the_next_holder_waits_once_for_all_groups_in_which_an_end_is_never_taken() {
    let mut world = World::named("end-not-taken");
    let mut viewer = world.viewer();
    let names = ["first", "second", "third", "fourth", "fifth"];
    let tabs = names.map(|name| {
        let keeper = world.path(name);
        viewer.opens_lines(&lines_of_an_agent_beside_a_process_whose_end_nobody_takes(
            &keeper,
        ))
    });
    let keepers = names.map(|name| {
        world.wait_for_the_file(name, "\n");
        world.file(name).trim().parse::<i32>().unwrap()
    });
    world.kill();
    let began = Instant::now();
    world.start();
    let mut viewer = world.viewer();
    let waited = began.elapsed();
    assert!(waited >= LONGEST_WAIT_FOR_A_PROGRAM, "{waited:?}");
    assert!(waited < 5 * LONGEST_WAIT_FOR_A_PROGRAM, "{waited:?}");
    for tab in tabs {
        assert_eq!(viewer.starts(tab.agent), Outcome::Accepted);
    }
    for keeper in keepers {
        send_signal(keeper, Signal::KILL);
    }
}

#[test]
fn a_program_that_an_agent_left_behind_runs_on_beside_the_next_holder() {
    let mut world = World::named("agent-is-gone");
    let mut viewer = world.viewer();
    let sleeper = world.path("sleeper");
    viewer.opens_lines(&format!(
        "sh -c 'trap \"\" HUP; echo $$ > {sleeper}; exec sleep 1000' &
         trap 'exit 0' HUP
         while :; do sleep 0.05; done"
    ));
    world.wait_for_the_file("sleeper", "\n");
    let sleeper = world.file("sleeper").trim().parse().unwrap();
    let agent = world.programs_that_ran()[0];
    world.kill();
    wait_until_it_is_gone(agent);
    world.start();
    world.viewer();
    assert!(is_there(sleeper));
    send_signal(sleeper, Signal::KILL);
}
