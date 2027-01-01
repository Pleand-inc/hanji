#![cfg(test)]

use hanji_protocol::tabs::TabChange;
use hanji_protocol::terminal::Status;

use super::added::{
    AN_HOUR, GOES_TO_WHAT_IS_BLOCKED, GOES_TO_WHAT_IS_DONE, PAUSE_OF_THE_PERSON, STAND_OF_A_LINE,
    is_blocked, is_done, noted, send_the_line, that_adds, works,
};
use crate::attention::that_is;
use crate::reports::places_that_were_looked_at;
use crate::typing::changes;
use crate::world::{World, row_of_the_list, tabs};

fn with_three_agents_that_wait() -> World {
    let mut world = that_adds(GOES_TO_WHAT_IS_BLOCKED, tabs(4));
    works(&mut world, 1);
    for tab in [2, 3, 4] {
        is_blocked(&mut world, tab);
        world.wait(200);
    }
    world
}

#[test]
fn the_window_stays_at_the_first_tab_that_is_blocked() {
    let mut world = with_three_agents_that_wait();
    world.wait_as_the_app_does(AN_HOUR);
    assert_eq!(world.shown_tab(), Some(2));
}

#[test]
fn the_window_goes_on_two_seconds_after_the_person_answered() {
    for sends in [send_the_line, |_: &mut World| ()] {
        let mut world = with_three_agents_that_wait();
        world.wait(AN_HOUR);
        world.type_text("1");
        sends(&mut world);
        works(&mut world, 2);
        world.wait_as_the_app_does(PAUSE_OF_THE_PERSON - 1);
        assert_eq!(world.shown_tab(), Some(2));
        world.wait_as_the_app_does(1);
        assert_eq!(world.shown_tab(), Some(3));
    }
}

#[test]
fn the_window_goes_on_two_seconds_after_the_person_went_to_a_tab_that_works() {
    let mut world = with_three_agents_that_wait();
    world.wait(AN_HOUR);
    world.click(1, (row_of_the_list(0), &[]));
    world.wait_as_the_app_does(PAUSE_OF_THE_PERSON - 1);
    assert_eq!(world.shown_tab(), Some(1));
    world.wait_as_the_app_does(1);
    assert_eq!(world.shown_tab(), Some(3));
}

#[test]
fn the_shown_tab_that_is_blocked_runs_its_own_function() {
    let opens = "(add-hook :tab-blocked (lambda (id) (open-drawer id)))";
    let mut world = that_adds(opens, tabs(1));
    is_blocked(&mut world, 1);
    assert!(matches!(
        changes(&world)[..],
        [TabChange::OpenDrawer { .. }]
    ));
}

#[test]
fn what_is_done_or_reports_an_error_waits_for_the_answer_to_the_shown_tab() {
    let notes = r#"
(add-hook :tab-done (note "done"))
(add-hook :tab-error (note "error"))"#;
    let mut world = that_adds(notes, tabs(3));
    is_blocked(&mut world, 1);
    is_done(&mut world, 2);
    world.report(30, that_is(Status::Error));
    world.wait(STAND_OF_A_LINE);
    assert_eq!(noted(&world), [""; 0]);

    works(&mut world, 1);
    assert_eq!(noted(&world), ["done 2", "error 3"]);
}

#[test]
fn a_shown_tab_that_is_done_holds_nothing_back_and_no_passed_tab_is_marked_as_seen() {
    let mut world = that_adds(GOES_TO_WHAT_IS_DONE, tabs(4));
    works(&mut world, 1);
    for tab in [2, 3, 4] {
        is_done(&mut world, tab);
        assert_eq!(world.shown_tab(), Some(tab));
        world.wait(200);
    }
    world.wait_as_the_app_does(AN_HOUR);
    assert_eq!(world.shown_tab(), Some(4));
    let looked_at = places_that_were_looked_at(&world).into_iter();
    let tabs = looked_at.map(|looking| looking.tab.unwrap().0);
    assert_eq!(tabs.collect::<Vec<_>>(), [2, 3, 4]);
}

#[test]
fn a_blocked_tab_in_a_window_behind_another_app_holds_nothing_back() {
    let mut world = that_adds(GOES_TO_WHAT_IS_BLOCKED, tabs(3));
    world.change_the_window(|window| window.is_active = false);
    for tab in [1, 2, 3] {
        is_blocked(&mut world, tab);
    }
    assert_eq!(world.shown_tab(), Some(3));
}
