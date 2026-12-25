#![cfg(test)]

use super::searched::{
    count, current, enter, enter_with_shift, find, letters, marks, with_the_rows,
};
use crate::holder_of_a_test::HolderOfATest;
use crate::world::{World, cell, row_of, tabs};

fn with_texts(texts: &[&str]) -> World {
    with_the_rows(texts.iter().map(|text| row_of(text)).collect())
}

#[test]
fn each_match_in_view_is_marked_and_one_is_the_current_one() {
    let mut world = with_texts(&["", "", "error", "an error", "error"]);

    find(&mut world, "error");
    world.press_and_let_go(enter());

    let of_the_second = letters(3, 3..8);
    assert_eq!(
        marks(&world),
        [letters(2, 0..5), of_the_second, letters(4, 0..5)]
    );
    assert_eq!(current(&world), Some(of_the_second));
}

#[test]
fn the_selection_of_the_searched_terminal_ends() {
    let mut world = with_texts(&["", "", "ls", "error"]);
    let selected = |world: &World| world.session.app.scene.terminals[0].selection;
    world.click(2, (cell(1, 2), &[]));
    assert_eq!(selected(&world), Some(letters(2, 0..2)));

    find(&mut world, "error");

    assert_eq!(selected(&world), None);
    assert_eq!(current(&world), Some(letters(3, 0..5)));
}

#[test]
fn the_steps_leave_the_clipboard_where_the_end_of_a_selection_copies() {
    let copies = "(set-options! :copy-on-select #t)";
    let mut world = World::with(HolderOfATest::with(tabs(1)), copies);
    world.show(10, &["ls", "", "error", "error"]);
    world.click(2, (cell(1, 0), &[]));
    assert_eq!(world.copied(), ["ls"]);

    find(&mut world, "error");
    world.press_and_let_go(enter());
    world.press_and_let_go(enter_with_shift());

    assert_eq!(count(&world), "1/2");
    assert_eq!(world.copied(), ["ls"]);
}
