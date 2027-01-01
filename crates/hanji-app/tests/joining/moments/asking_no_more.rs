#![cfg(test)]

use hanji_protocol::terminal::{BlockedBy, Status};

use super::added::{
    NOTES_WHAT_IS_DONE, PAUSE_OF_THE_PERSON, STAND_OF_A_LINE, is_blocked, is_done, noted, seen,
    send_the_line, that_adds, that_notes_what_is_done, works,
};
use crate::attention::{blocked_by, ended_with, that_is};
use crate::world::{World, row_of_the_list, tab, tabs};

const NOTES_WHAT_WAITS_AND_ERRORS: &str = r#"
(add-hook :tab-blocked (note "blocked"))
(add-hook :tab-error (note "error"))"#;
const NOTE_TWO_FOR_WHAT_WAITS: &str = r#"
(add-hook :tab-blocked (note "first"))
(add-hook :tab-blocked (note "second"))"#;
const NOTHING: [&str; 0] = [];

fn with_a_function_that_waits_for_the_second_tab() -> World {
    let mut world = that_adds(NOTES_WHAT_WAITS_AND_ERRORS, tabs(2));
    world.type_text("a");
    is_blocked(&mut world, 2);
    world
}

fn do_nothing_for_two_minutes(world: &mut World) {
    world.wait(STAND_OF_A_LINE);
    world.wait(STAND_OF_A_LINE);
}

#[test]
fn a_tab_that_was_answered_meanwhile_runs_none_of_its_functions() {
    let mut world = that_adds(NOTE_TWO_FOR_WHAT_WAITS, tabs(2));
    world.type_text("a");
    is_blocked(&mut world, 2);
    works(&mut world, 2);
    do_nothing_for_two_minutes(&mut world);
    assert_eq!(noted(&world), NOTHING);
}

#[test]
fn a_tab_that_asks_with_something_else_runs_the_function_of_that_alone() {
    let mut world = with_a_function_that_waits_for_the_second_tab();
    world.report(20, that_is(Status::Error));
    do_nothing_for_two_minutes(&mut world);
    assert_eq!(noted(&world), ["error 2"]);
}

#[test]
fn a_tab_that_waits_for_another_kind_of_answer_runs_its_function_once() {
    let mut world = with_a_function_that_waits_for_the_second_tab();
    world.report(20, blocked_by(BlockedBy::Question));
    do_nothing_for_two_minutes(&mut world);
    assert_eq!(noted(&world), ["blocked 2"]);
}

#[test]
fn a_tab_that_is_closed_runs_nothing() {
    let mut world = with_a_function_that_waits_for_the_second_tab();
    world.tell_the_tabs(tabs(1));
    do_nothing_for_two_minutes(&mut world);
    assert_eq!(noted(&world), NOTHING);
}

#[test]
fn a_done_that_was_seen_in_passing_runs_nothing() {
    let mut world = that_notes_what_is_done(3);
    world.click(1, (row_of_the_list(1), &[]));
    is_done(&mut world, 3);
    world.click(1, (row_of_the_list(2), &[]));
    world.wait(1_500);
    world.tell_the_tabs(vec![tab(1), tab(2), seen(tab(3))]);
    world.click(1, (row_of_the_list(0), &[]));
    do_nothing_for_two_minutes(&mut world);
    assert_eq!(noted(&world), NOTHING);
}

#[test]
fn an_error_of_an_ended_agent_that_was_seen_in_passing_runs_nothing() {
    let mut world = that_adds(NOTES_WHAT_WAITS_AND_ERRORS, tabs(3));
    world.click(1, (row_of_the_list(1), &[]));
    world.report(30, that_is(Status::Error));
    world
        .holder
        .set_the_terminal(ended_with(30, that_is(Status::Error)));
    world.click(1, (row_of_the_list(2), &[]));
    world.wait(1_500);
    world.tell_the_tabs(vec![tab(1), tab(2), seen(tab(3))]);
    world.click(1, (row_of_the_list(0), &[]));
    do_nothing_for_two_minutes(&mut world);
    assert_eq!(noted(&world), NOTHING);
}

#[test]
fn a_done_that_was_seen_on_another_device_runs_nothing() {
    let mut world = that_notes_what_is_done(2);
    world.tell_the_tabs(vec![tab(1), seen(tab(2))]);
    is_done(&mut world, 2);
    do_nothing_for_two_minutes(&mut world);
    assert_eq!(noted(&world), NOTHING);
}

#[test]
fn a_done_that_was_seen_in_the_tab_that_is_still_shown_runs_its_function() {
    let mut world = that_notes_what_is_done(1);
    send_the_line(&mut world);
    is_done(&mut world, 1);
    world.wait(1_500);
    world.tell_the_tabs(vec![seen(tab(1))]);
    world.wait(PAUSE_OF_THE_PERSON - 1_501);
    assert_eq!(noted(&world), NOTHING);
    world.wait(1);
    assert_eq!(noted(&world), ["done 1"]);
}

fn whose_first_function_waits_for_the_holder() -> World {
    let functions = format!(
        "(add-hook :tab-done (lambda (id) (begin (select-tab id) (name-tab id \"결제\"))))
{NOTES_WHAT_IS_DONE}"
    );
    let mut world = that_adds(&functions, tabs(2));
    is_done(&mut world, 2);
    world.wait(3_000);
    world
}

#[test]
fn the_second_function_runs_for_a_tab_that_works_again_by_then() {
    let mut world = whose_first_function_waits_for_the_holder();
    works(&mut world, 2);
    assert_eq!(noted(&world), NOTHING);
    world.holder.accept_the_last();
    world.settle();
    assert_eq!(noted(&world), ["done 2"]);
}

#[test]
fn the_second_function_runs_after_a_first_one_that_took_long() {
    let mut world = whose_first_function_waits_for_the_holder();
    world.tell_the_tabs(vec![tab(1), seen(tab(2))]);
    assert_eq!(noted(&world), NOTHING);
    world.holder.accept_the_last();
    world.settle();
    assert_eq!(noted(&world), ["done 2"]);
}

#[test]
fn a_tab_that_is_done_twice_while_its_function_waits_runs_it_once() {
    let mut world = that_notes_what_is_done(2);
    world.type_text("a");
    is_done(&mut world, 2);
    works(&mut world, 2);
    is_done(&mut world, 2);
    do_nothing_for_two_minutes(&mut world);
    assert_eq!(noted(&world), ["done 2"]);
}

#[test]
fn a_tab_that_asks_anew_while_its_function_waits_runs_it_once() {
    let mut world = with_a_function_that_waits_for_the_second_tab();
    works(&mut world, 2);
    is_blocked(&mut world, 2);
    do_nothing_for_two_minutes(&mut world);
    assert_eq!(noted(&world), ["blocked 2"]);
}
