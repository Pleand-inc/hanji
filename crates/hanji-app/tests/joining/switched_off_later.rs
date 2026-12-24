#![cfg(test)]

use crate::attaching::MILLISECONDS_OF_A_TRY;
use crate::holder_of_a_test::HolderOfATest;
use crate::installing::SWITCHED_OFF;
use crate::world::{World, tabs};

const TRY_AGAIN: &str = "다시 시도";

fn attached_while_the_switch_is_off(row: &str) -> World {
    let mut world = World::unattached(HolderOfATest::with(tabs(1)), "");
    world.use_the_launchctl("exit 119");
    world.begin_the_holder();
    world.show_the_window();
    world.show(10, &[row]);
    world
}

fn shows(world: &World, text: &str) -> bool {
    world.last_elements().iter().any(|label| label == text)
}

#[test]
fn a_holder_that_runs_while_it_is_switched_off_is_attached_to_and_the_switch_stays() {
    let mut world = attached_while_the_switch_is_off("ready");
    world.wait(MILLISECONDS_OF_A_TRY);
    assert_eq!(world.rows_shown(0)[0], "ready");
    assert!(!shows(&world, SWITCHED_OFF));
    assert_eq!(world.holder.count_of_the_attached, 1);
    assert_eq!(world.asked_of_launchctl(), [""; 0]);
}

#[test]
fn a_lost_holder_that_was_switched_off_is_told_with_a_button_in_the_place_of_the_rows() {
    let mut world = attached_while_the_switch_is_off("last");
    world.end_the_holder();
    assert!(world.notice().is_some());
    world.wait_for_another_program(|world| shows(world, SWITCHED_OFF));
    assert!(shows(&world, TRY_AGAIN));
    assert_eq!(world.notice(), None);
}
