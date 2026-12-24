#![cfg(test)]

use crate::newer::{lies_ready_and_acts, takes_over};
use crate::plan::{BYTES_ADDED_TO_A_LARGE_STATE, TITLE_OF_A_SCREEN_WITH_A_LARGE_STATE};
use crate::world::{World, is_there};

const TERMINALS: usize = 8;
const GIBIBYTE: usize = 1_073_741_824;

#[test]
fn a_state_of_a_gibibyte_is_handed_over() {
    assert_eq!(TERMINALS * BYTES_ADDED_TO_A_LARGE_STATE, GIBIBYTE);
    let world = World::named("gibibyte");
    let mut viewer = world.viewer();
    let agents = [(); TERMINALS].map(|()| {
        viewer
            .opens_lines(&format!(
                "printf '\\033]2;{TITLE_OF_A_SCREEN_WITH_A_LARGE_STATE}\\007'; echo ready; exec cat"
            ))
            .agent
    });
    viewer.shows(&agents);
    for agent in agents {
        viewer.until_it_shows(agent, "ready");
    }
    viewer.ping();
    let length = world.path("length");
    lies_ready_and_acts(&world, &format!("/usr/bin/stat -f %z > {length} <&0"), ":");
    takes_over(&world);
    assert!(world.file("length").trim().parse::<usize>().unwrap() > GIBIBYTE);
    let mut later = world.viewer();
    later.shows(&agents);
    for agent in agents {
        later.until_it_shows(agent, "ready");
    }
    assert!(world.programs_that_ran().into_iter().all(is_there));
}
