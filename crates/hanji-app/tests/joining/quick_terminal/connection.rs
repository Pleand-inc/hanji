#![cfg(test)]

use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::State;

use super::opened::{SHELL, hidden, requests, show, shown};
use super::without_a_shell::{assert_shows_the_reason, reasons_that_turn_away};
use crate::drawn::{cursors, last_picture};
use crate::holder_of_a_test::HolderOfATest;
use crate::world::World;

const LOST: &str = "터미널과 연결이 끊겼어요. 다시 연결하고 있어요";
const MILLISECONDS_UNTIL_IT_IS_ATTACHED_AGAIN: u64 = 2_000;
const MILLISECONDS_OF_A_STEP: u64 = 100;

fn that_lost_its_holder() -> World {
    let mut world = shown();
    world.show(SHELL, &["last"]);
    world.end_the_holder();
    world
}

fn wait_until_it_is_attached_again(world: &mut World) {
    for _ in 0..MILLISECONDS_UNTIL_IT_IS_ATTACHED_AGAIN / MILLISECONDS_OF_A_STEP {
        world.wait(MILLISECONDS_OF_A_STEP);
    }
}

#[test]
fn a_lost_holder_leaves_the_faint_rows_without_a_cursor_and_a_notice() {
    let world = that_lost_its_holder();

    assert!(world.session.app.scene.terminals[0].is_lost);
    assert_eq!(world.rows_shown(0)[0], "last");
    assert_eq!(cursors(last_picture(&world)), []);
    assert_eq!(world.notice(), Some(LOST));
}

#[test]
fn the_same_shell_is_shown_again_within_2_seconds() {
    let mut world = that_lost_its_holder();
    world.show(SHELL, &["present"]);

    world.begin_the_holder();
    wait_until_it_is_attached_again(&mut world);

    assert!(!world.session.app.scene.terminals[0].is_lost);
    assert_eq!(world.rows_shown(0)[0], "present");
    assert_eq!(world.notice(), None);
    world.type_text("a");
    assert_eq!(world.typed(SHELL), "a");
}

#[test]
fn another_holder_starts_a_new_shell() {
    let mut world = that_lost_its_holder();
    world.holder.number += 1;
    world.holder.terminals.clear();
    world.holder.screens.clear();
    world.forget();

    world.begin_the_holder();
    wait_until_it_is_attached_again(&mut world);

    assert_eq!(requests(&world).len(), 1);
    assert_eq!(world.rows_shown(0)[0], "");
    assert_eq!(world.notice(), None);
}

#[test]
fn a_shell_whose_answer_was_lost_is_asked_for_again() {
    let mut world = hidden(HolderOfATest::with(Vec::new()), "");
    show(&mut world);
    assert_eq!(requests(&world).len(), 1);
    world.end_the_holder();
    world.holder.set_the_state_of(SHELL, State::Running);
    world.holder.quick_shell = Some(TerminalNumber(SHELL));

    world.begin_the_holder();
    wait_until_it_is_attached_again(&mut world);
    world.show(SHELL, &["$"]);

    assert_eq!(world.rows_shown(0)[0], "$");
}

#[test]
fn a_reason_that_no_further_try_changes_takes_the_place_of_the_rows() {
    for (reason, text) in reasons_that_turn_away() {
        let mut world = that_lost_its_holder();
        world.holder.turns_away_with = Some(reason);

        world.begin_the_holder();
        wait_until_it_is_attached_again(&mut world);

        assert_shows_the_reason(&world, text);
    }
}
