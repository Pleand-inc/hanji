#![cfg(test)]

use std::time::Duration;

use crate::plan::{CLOCK_STANDS_STILL, WORDS_THAT_MAKE_THE_ENGINE_FAIL};
use crate::world::{World, wait_until};

fn waits_for_the_fault(world: &World, count: usize) {
    wait_until("a fault", || {
        let log = world.log();
        let faults = log.iter().filter(|line| line.kind == "engine-failed");
        faults.count() == count
    });
}

#[test]
fn a_program_is_told_to_draw_again_only_after_ten_seconds_without_a_fault() {
    let mut world = World::named("later-faults");
    let mut viewer = world.viewer();
    let file = world.path("signals");
    let [first, second, next, third] =
        ["first", "second", "next", "third"].map(|name| world.path(name));
    let agent = viewer
        .opens_lines(&format!(
            "trap 'echo drawn >> {file}' WINCH
             until [ -e {first} ]; do sleep 0.02; done
             echo {WORDS_THAT_MAKE_THE_ENGINE_FAIL}
             until [ -e {second} ]; do sleep 0.02; done
             echo {WORDS_THAT_MAKE_THE_ENGINE_FAIL}
             until [ -e {next} ]; do sleep 0.02; done
             echo next
             until [ -e {third} ]; do sleep 0.02; done
             echo {WORDS_THAT_MAKE_THE_ENGINE_FAIL}
             while :; do sleep 0.02; done"
        ))
        .agent;
    viewer.shows(&[agent]);
    world.holds(CLOCK_STANDS_STILL);
    world.holds("first");
    waits_for_the_fault(&world, 1);
    world.wait_for_the_file("signals", "drawn\n");
    world.time_passes(Duration::from_secs(9));
    world.holds("second");
    waits_for_the_fault(&world, 2);
    world.holds_no_more(CLOCK_STANDS_STILL);
    world.holds("next");
    viewer.until_it_shows(agent, "next");
    assert_eq!(world.file("signals"), "drawn\n");
    world.time_passes(Duration::from_secs(11));
    world.holds("third");
    waits_for_the_fault(&world, 3);
    world.wait_for_the_file("signals", "drawn\ndrawn\n");
    viewer.ping();
    assert_eq!(world.file("signals"), "drawn\ndrawn\n");
}
