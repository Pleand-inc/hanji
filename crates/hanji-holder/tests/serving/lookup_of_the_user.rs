#![cfg(test)]

use crate::plan::USER_IS_NOT_LOOKED_UP;
use crate::viewer::opening;
use crate::world::World;

#[test]
fn a_lookup_of_the_user_that_does_not_answer_holds_up_no_other_terminal_and_no_viewer() {
    let world = World::named("slow-lookup");
    let mut viewer = world.viewer();
    let read = world.path("read");
    let agent = viewer
        .opens_lines(&format!(
            "(n=0; while :; do echo \"second $n.\"; n=$((n+1)); sleep 1; done) & exec cat > {read}"
        ))
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "second 0.");
    world.holds(USER_IS_NOT_LOOKED_UP);
    let mut other = world.viewer();
    let slow = other.begins_to_open(opening(&["/bin/cat"]));
    for number in 1..=3 {
        viewer.until_it_shows(agent, &format!("second {number}."));
        let line = format!("typed after {number}\n");
        viewer.types(agent, &line);
        world.wait_for_the_file("read", &line);
    }
    other.shows(&[agent]);
    other.until_it_shows(agent, "second 3.");
    assert!(other.reads_history(agent, (0, 1)).is_ok());
    assert!(!other.outcomes.contains_key(&slow));
    world.holds_no_more(USER_IS_NOT_LOOKED_UP);
    other.tab_of(slow);
}
