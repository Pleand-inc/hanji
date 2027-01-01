#![cfg(test)]

use hanji_protocol::tabs::TabChange;

use super::palette::{
    ANOTHER_FOLDER, DRAWER, LAST, NEW_TAB, area_of_the_row, chosen, on_the_row, opened_over,
    opened_with_the_init, press_times, write,
};
use crate::first_start::shown::reads_the_files_again;
use crate::pressed_keys::{DOWN, ENTER, UP, named, repeated};
use crate::settings::shown::write_a_file;
use crate::typing::changes;
use crate::world::{World, tabs};

const TAB_BEFORE: &str = "이전 탭";
const TAB_TO_CHECK: &str = "확인할 다음 탭";
const HEIGHT_OF_A_ROW: f32 = 36.0;
const MORE_THAN_EVERY_ROW: usize = 40;
const ONE: &str = "(define-command 'one (lambda () #t))";
const ONE_AND_TWO: &str = "
(define-command 'one (lambda () #t))
(define-command 'two (lambda () #t))";

fn hold_the_arrow_down(world: &mut World) {
    world.press(named(DOWN));
    for _ in 0..MORE_THAN_EVERY_ROW {
        world.press(repeated(named(DOWN)));
    }
}

fn is_seen_whole(world: &World, title: &str) -> bool {
    (area_of_the_row(world, title).height - HEIGHT_OF_A_ROW).abs() < f32::EPSILON
}

#[test]
fn the_arrows_choose_the_next_and_the_one_before_and_stay_at_the_ends() {
    let mut world = opened_over(tabs(1));
    assert_eq!(chosen(&world), Some(NEW_TAB));

    press_times(&mut world, (UP, 1));
    assert_eq!(chosen(&world), Some(NEW_TAB));
    press_times(&mut world, (DOWN, 2));
    assert_eq!(chosen(&world), Some(TAB_BEFORE));
    press_times(&mut world, (UP, 1));
    assert_eq!(chosen(&world), Some(ANOTHER_FOLDER));
    hold_the_arrow_down(&mut world);

    assert_eq!(chosen(&world), Some(LAST));
    assert!(is_seen_whole(&world, LAST));
}

#[test]
fn a_changed_text_chooses_the_first_command_and_shows_it_whole() {
    let mut world = opened_over(tabs(1));
    hold_the_arrow_down(&mut world);

    write(&mut world, "탭");

    assert_eq!(chosen(&world), Some(NEW_TAB));
    assert!(is_seen_whole(&world, NEW_TAB));
}

#[test]
fn a_moved_pointer_chooses_and_one_that_rests_does_not() {
    let mut world = opened_over(tabs(1));
    let point = on_the_row(&world, TAB_BEFORE);

    world.move_to((point, &[]));
    assert_eq!(chosen(&world), Some(TAB_BEFORE));
    press_times(&mut world, (DOWN, 2));
    world.wait(1_000);

    assert_eq!(chosen(&world), Some(TAB_TO_CHECK));
}

#[test]
fn a_list_that_a_saved_file_changed_keeps_the_place_or_takes_the_last() {
    let mut fewer = opened_with_the_init(tabs(1), ONE_AND_TWO);
    hold_the_arrow_down(&mut fewer);
    assert_eq!(chosen(&fewer), Some("two"));
    let mut more = opened_with_the_init(tabs(1), ONE);
    press_times(&mut more, (DOWN, 2));

    for (world, files) in [(&mut fewer, ONE), (&mut more, ONE_AND_TWO)] {
        write_a_file(world, ("init.scm", files));
        reads_the_files_again(world);
    }

    assert_eq!(chosen(&fewer), Some("one"));
    assert_eq!(chosen(&more), Some(TAB_BEFORE));
}

#[test]
fn a_command_that_comes_into_an_empty_list_is_chosen_and_return_runs_it() {
    let review = "(define-command 'review :title \"리뷰 탭 열기\" (lambda () (open-tab)))";
    let mut world = opened_over(tabs(1));
    write(&mut world, "리뷰");
    assert_eq!(chosen(&world), None);

    write_a_file(&world, ("init.scm", review));
    reads_the_files_again(&mut world);

    assert_eq!(chosen(&world), Some("리뷰 탭 열기"));
    world.press_and_let_go(named(ENTER));
    assert!(matches!(changes(&world)[..], [TabChange::Open(_)]));
}

#[test]
fn voiceover_gets_the_title_of_each_command_that_becomes_the_chosen_one() {
    let mut world = opened_over(tabs(1));

    press_times(&mut world, (DOWN, 1));
    write(&mut world, "서랍");
    write(&mut world, "zzz");

    assert_eq!(world.announced(), [NEW_TAB, ANOTHER_FOLDER, DRAWER]);
}

#[test]
fn voiceover_gets_nothing_for_a_move_of_the_pointer() {
    let mut world = opened_over(tabs(1));
    let point = on_the_row(&world, TAB_BEFORE);

    world.move_to((point, &[]));

    assert_eq!(chosen(&world), Some(TAB_BEFORE));
    assert_eq!(world.announced(), [NEW_TAB]);
}
