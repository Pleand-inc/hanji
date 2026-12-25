#![cfg(test)]

use super::searched::{
    ROWS_OF_THE_HISTORY, bar, current, enter, enter_with_shift, find, over_the_first_rows_of,
    over_the_last_rows_of, row_of_the_current_match, with_the_output,
};
use crate::world::{World, cell};

const MIDDLE: u16 = 14;
const FURTHER_BACK_THAN_THE_HISTORY: f32 = 2_000.0;

fn with_a_match_in(row: u64) -> World {
    with_the_output(&[(row, "error")], ROWS_OF_THE_HISTORY)
}

fn row_in_the_view(world: &World) -> u16 {
    current(world).unwrap().start.row
}

fn stands_over_the_first_rows(world: &World) -> bool {
    bar(world) == Some(over_the_first_rows_of(world.area_of_the_terminal(0)))
}

fn stands_over_the_last_rows(world: &World) -> bool {
    bar(world) == Some(over_the_last_rows_of(world.area_of_the_terminal(0)))
}

#[test]
fn a_match_that_is_in_view_and_beside_the_bar_leaves_the_view() {
    let words = [(1_002, "error 1"), (1_020, "error 2")];
    let mut world = with_the_output(&words, ROWS_OF_THE_HISTORY);
    let before = world.rows_shown(0);

    find(&mut world, "error");
    assert_eq!(row_in_the_view(&world), 20);
    world.press_and_let_go(enter());

    assert_eq!(row_in_the_view(&world), 2);
    assert_eq!(world.rows_shown(0), before);
}

#[test]
fn a_match_far_away_or_under_the_bar_is_shown_in_the_middle() {
    for row in [500, 1_001] {
        let mut world = with_a_match_in(row);

        find(&mut world, "error");

        assert_eq!(row_in_the_view(&world), MIDDLE, "{row}");
        assert!(stands_over_the_first_rows(&world));
    }
}

#[test]
fn a_match_near_the_beginning_of_the_history_is_shown_with_its_first_row() {
    let mut world = with_a_match_in(9);

    find(&mut world, "error");

    assert_eq!(world.rows_shown(0)[0], "0");
    assert_eq!(row_in_the_view(&world), 9);
    assert!(stands_over_the_first_rows(&world));
}

#[test]
fn a_match_near_the_end_of_the_screen_is_shown_with_its_last_row() {
    let mut world = with_a_match_in(1_025);
    world.turn_the_wheel(FURTHER_BACK_THAN_THE_HISTORY, (cell(1, 1), &[]));
    assert_eq!(world.rows_shown(0)[0], "0");

    find(&mut world, "error");

    assert_eq!(world.rows_shown(0)[27], "1027");
    assert_eq!(row_in_the_view(&world), 25);
}

#[test]
fn the_bar_leaves_the_first_rows_to_a_match_in_the_oldest_row() {
    let mut world = with_a_match_in(0);

    find(&mut world, "error");

    assert_eq!(row_in_the_view(&world), 0);
    assert!(stands_over_the_last_rows(&world));
}

#[test]
fn the_bar_goes_back_to_the_first_rows_for_a_match_under_it_at_the_last() {
    let words = [(0, "error 0"), (27, "error 27")];
    let mut world = with_the_output(&words, ROWS_OF_THE_HISTORY);
    find(&mut world, "error");
    world.press_and_let_go(enter());
    assert_eq!(row_of_the_current_match(&world), "error 0");
    assert!(stands_over_the_last_rows(&world));
    let before = world.rows_shown(0);

    world.press_and_let_go(enter_with_shift());

    assert_eq!(row_of_the_current_match(&world), "error 27");
    assert_eq!(row_in_the_view(&world), 27);
    assert!(stands_over_the_first_rows(&world));
    assert_eq!(world.rows_shown(0), before);
}
