#![cfg(test)]

use hanji_configuration::pipe::order::{OpeningOfTheWindow, Order};

use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::command;
use crate::settings::shown::{READS_AGAIN, opened_with, shown_in, write_a_file};
use crate::world::{World, tabs};

const NAME: &str = "시작할 때 최대화";
const NONE: [bool; 0] = [];
const ON: &str = "set start-maximised on";
const OFF: &str = "set start-maximised off";
const TAKES_SEVERAL_TURNS: &str = "
(define (count-down number) (if (zero? number) 0 (count-down (- number 1))))
(count-down 20000)
(set-options! :start-maximised #t)";
const TURNS_ON_AND_FAILS: &str = "(set-options! :start-maximised #t) (car '())";

fn openings(world: &World) -> Vec<bool> {
    let orders = world.orders.iter();
    orders
        .filter_map(|order| {
            if let Order::OpenTheWindow(OpeningOfTheWindow { fills_its_screen }) = order {
                Some(*fills_its_screen)
            } else {
                None
            }
        })
        .collect()
}

fn begun_with(files: &[(&str, &str)]) -> World {
    let mut world = World::unattached_as_shipped(HolderOfATest::with(tabs(1)));
    for file in files {
        write_a_file(&world, *file);
    }
    world.begin_the_holder();
    world.begin_the_session_again();
    world
}

#[test]
fn the_window_is_ordered_to_open_once_and_as_the_option_says() {
    for (files, fills_its_screen) in [
        (vec![], false),
        (vec![("hanjirc", OFF)], false),
        (vec![("hanjirc", ON)], true),
    ] {
        let mut world = begun_with(&files);
        world.show_the_window();
        assert_eq!(openings(&world), [fills_its_screen], "{files:?}");
    }
}

#[test]
fn the_window_is_ordered_to_open_before_it_told_its_state_and_after_the_configuration_was_read() {
    let mut world = begun_with(&[("init.scm", TAKES_SEVERAL_TURNS)]);
    world.turn();
    assert_eq!(openings(&world), NONE);

    world.settle();

    assert_eq!(world.session.app.window(), None);
    assert_eq!(openings(&world), [true]);
}

#[test]
fn the_configuration_in_the_place_of_one_that_fails_says_how_the_window_opens() {
    let mut world = begun_with(&[("init.scm", TURNS_ON_AND_FAILS)]);

    world.settle();

    assert_eq!(openings(&world), [false]);
}

#[test]
fn an_option_that_changes_while_the_app_runs_is_followed_at_the_next_start_alone() {
    for (before, (after, words), fills_its_screen) in
        [(OFF, (ON, "켬"), true), (ON, (OFF, "끔"), false)]
    {
        let files = [("init.scm", READS_AGAIN), ("hanjirc", before)];
        let mut world = opened_with(tabs(1), &files);
        write_a_file(&world, ("hanjirc", after));
        world.press_and_let_go(command("u"));
        let told = format!("hanjirc에서 정한 값이에요: {words}");
        assert_eq!(shown_in(&world, NAME), [told]);
        assert_eq!(openings(&world), NONE);

        world.start_the_app_again();

        assert_eq!(openings(&world), [fills_its_screen]);
    }
}
