#![cfg(test)]

use super::searched::{
    ROWS_OF_THE_HISTORY, THREE_ERRORS, count, enter, enter_with_shift, find,
    row_of_the_current_match, with_the_output, with_the_rows, word, write_over_the_row,
    write_the_output,
};
use crate::pressed_keys::command;
use crate::world::{World, row_of};

const ERRORS_ON_THE_SCREEN: [(u64, &str); 3] = [(3, "error 3"), (6, "error 6"), (9, "error 9")];

fn at_the_newest_of_three() -> World {
    let mut world = with_the_output(&THREE_ERRORS, ROWS_OF_THE_HISTORY);
    find(&mut world, "error");
    world
}

fn at_the_middle_of(words: &[(u64, &str)], rows_of_the_history: u64) -> World {
    let mut world = with_the_output(words, rows_of_the_history);
    find(&mut world, "error");
    world.press_and_let_go(enter());
    assert_eq!(count(&world), "2/3");
    world
}

#[test]
fn enter_goes_to_the_older_match_and_goes_round_after_the_oldest() {
    let mut world = at_the_newest_of_three();

    for (row, wanted) in [
        ("error 200", "2/3"),
        ("error 10", "3/3"),
        ("error 900", "1/3"),
    ] {
        world.press_and_let_go(enter());

        assert_eq!(row_of_the_current_match(&world), row);
        assert_eq!(count(&world), wanted);
    }
}

#[test]
fn shift_with_enter_goes_to_the_newer_match_and_goes_round_before_the_newest() {
    let mut world = at_the_newest_of_three();

    for (row, wanted) in [
        ("error 10", "3/3"),
        ("error 200", "2/3"),
        ("error 900", "1/3"),
    ] {
        world.press_and_let_go(enter_with_shift());

        assert_eq!(row_of_the_current_match(&world), row);
        assert_eq!(count(&world), wanted);
    }
}

#[test]
fn enter_in_a_composition_confirms_it_and_goes_to_the_older_match() {
    let mut world = with_the_rows(vec![row_of("결제 1"), row_of("결제 2")]);
    world.press_and_let_go(command("f"));
    world.compose("결");
    world.confirm("결");
    world.compose("제");
    assert_eq!(count(&world), "1/2");

    world.confirm("제");
    world.press_and_let_go(enter());

    assert_eq!(word(&world), "결제");
    assert_eq!(count(&world), "2/2");
    assert_eq!(row_of_the_current_match(&world), "결제 1");
}

#[test]
fn a_step_counts_what_was_written_since_the_count() {
    let mut world = with_the_output(&THREE_ERRORS[..2], 280);
    find(&mut world, "error");
    assert_eq!(count(&world), "1/2");
    write_over_the_row(&mut world, (20, "error 300"));

    world.press_and_let_go(enter());

    assert_eq!(row_of_the_current_match(&world), "error 10");
    assert_eq!(count(&world), "3/3");
}

#[test]
fn a_step_from_a_match_that_was_written_over_goes_to_the_newest() {
    let mut world = at_the_middle_of(&ERRORS_ON_THE_SCREEN, 0);
    write_over_the_row(&mut world, (6, "ready"));

    world.press_and_let_go(enter());

    assert_eq!(row_of_the_current_match(&world), "error 9");
    assert_eq!(count(&world), "1/2");
}

#[test]
fn a_step_after_the_rows_got_another_numbering_goes_to_the_newest() {
    let mut world = at_the_middle_of(&THREE_ERRORS, ROWS_OF_THE_HISTORY);
    world.numbering = 2;
    write_the_output(&mut world, &THREE_ERRORS, ROWS_OF_THE_HISTORY);
    assert_eq!(count(&world), "2/3");

    world.press_and_let_go(enter());

    assert_eq!(row_of_the_current_match(&world), "error 900");
    assert_eq!(count(&world), "1/3");
}
