#![cfg(test)]

use super::searched::{
    THREE_ERRORS, count, current, find, letters, marks, with_the_output, with_the_rows,
    write_over_the_row,
};
use crate::world::{World, row_of};

fn with_two_matches_in_view() -> World {
    let rows = ["", "", "", "error", "", "error", "", ""];
    let mut world = with_the_rows(rows.iter().map(|text| row_of(text)).collect());
    find(&mut world, "error");
    assert_eq!(marks(&world), [letters(3, 0..5), letters(5, 0..5)]);
    assert_eq!(count(&world), "1/2");
    world
}

#[test]
fn the_word_written_again_leaves_the_count_and_the_view() {
    let mut world = with_the_output(&THREE_ERRORS[..2], 280);
    find(&mut world, "error");
    let before = world.rows_shown(0);

    write_over_the_row(&mut world, (20, "error 300"));

    assert_eq!(count(&world), "1/2");
    assert_eq!(world.rows_shown(0), before);
}

#[test]
fn a_match_that_is_written_over_loses_its_mark_alone() {
    let mut world = with_two_matches_in_view();

    write_over_the_row(&mut world, (5, "ready"));

    assert_eq!(world.rows_shown(0)[5], "ready");
    assert_eq!(marks(&world), [letters(3, 0..5)]);
    assert_eq!(current(&world), None);
    assert_eq!(count(&world), "1/2");
}

#[test]
fn the_word_written_into_the_view_gets_no_mark() {
    let mut world = with_two_matches_in_view();

    write_over_the_row(&mut world, (7, "error"));

    assert_eq!(world.rows_shown(0)[7], "error");
    assert_eq!(marks(&world), [letters(3, 0..5), letters(5, 0..5)]);
    assert_eq!(count(&world), "1/2");
}
