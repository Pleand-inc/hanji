#![cfg(test)]

use hanji_configuration::pipe::order::Order;

use crate::world::{World, tab, tabs};

const LONGER_THAN_A_REST: u64 = 2_000;
const A_MINUTE: u64 = 60_000;
const MILLISECONDS_BETWEEN_TWO_LINES: u64 = 20;
const LINES_IN_TEN_SECONDS: u64 = 500;

fn count_of_the_told_sets(world: &World) -> usize {
    let orders = world.orders.iter();
    orders
        .filter(|order| matches!(order, Order::ShowElements(_)))
        .count()
}

fn whose_elements_rest(count: u64) -> World {
    let mut world = World::of(tabs(count));
    world.wait(LONGER_THAN_A_REST);
    world.wait(LONGER_THAN_A_REST);
    world.forget();
    world
}

#[test]
fn a_stream_of_output_is_told_once_a_second_while_it_goes_on() {
    let mut world = whose_elements_rest(1);
    for line in 0..LINES_IN_TEN_SECONDS {
        world.show(10, &[&format!("line {line}")]);
        world.wait_as_the_app_does(MILLISECONDS_BETWEEN_TWO_LINES);
    }
    let count = count_of_the_told_sets(&world);
    assert!((9..=11).contains(&count), "{count}");
}

#[test]
fn a_second_tab_within_a_second_is_told_a_second_after_the_first() {
    let mut world = whose_elements_rest(1);
    world.tell_the_tabs(tabs(2));
    assert!(world.has_told_an_element("탭 2"));
    world.wait_as_the_app_does(300);
    world.tell_the_tabs(tabs(3));
    world.wait_as_the_app_does(699);
    assert!(!world.has_told_an_element("탭 3"));
    world.wait_as_the_app_does(1);
    assert!(world.has_told_an_element("탭 3"));
}

#[test]
fn a_closed_tab_is_told_as_gone_within_a_second_while_the_terminal_rests() {
    let mut world = whose_elements_rest(2);
    world.tell_the_tabs(tabs(3));
    world.wait_as_the_app_does(300);
    world.tell_the_tabs(vec![tab(1), tab(3)]);
    assert!(world.has_told_an_element("탭 2"));
    world.wait_as_the_app_does(1_000);
    assert!(!world.has_told_an_element("탭 2"));
    assert!(world.has_told_an_element("탭 3"));
    world.forget();
    world.wait_as_the_app_does(A_MINUTE);
    assert_eq!(count_of_the_told_sets(&world), 0);
}

#[test]
fn a_tab_that_closed_behind_a_hidden_window_is_told_as_gone_when_it_is_shown() {
    let mut world = whose_elements_rest(3);
    world.change_the_window(|window| window.is_visible = false);
    world.forget();
    world.tell_the_tabs(vec![tab(1), tab(3)]);
    world.wait_as_the_app_does(A_MINUTE);
    assert_eq!(count_of_the_told_sets(&world), 0);
    assert!(world.has_told_an_element("탭 2"));
    world.change_the_window(|window| window.is_visible = true);
    assert!(!world.has_told_an_element("탭 2"));
    assert!(world.has_told_an_element("탭 3"));
}

#[test]
fn a_change_that_waits_when_the_window_is_hidden_is_told_when_it_is_shown() {
    let mut world = whose_elements_rest(2);
    world.tell_the_tabs(tabs(3));
    world.wait_as_the_app_does(300);
    world.tell_the_tabs(vec![tab(1), tab(3)]);
    world.change_the_window(|window| window.is_visible = false);
    world.forget();
    world.wait(A_MINUTE);
    assert_eq!(count_of_the_told_sets(&world), 0);
    assert!(world.has_told_an_element("탭 2"));
    world.change_the_window(|window| window.is_visible = true);
    assert!(!world.has_told_an_element("탭 2"));
}
