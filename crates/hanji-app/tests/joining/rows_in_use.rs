#![cfg(test)]

use hanji_configuration::pipe::shape::Point;
use hanji_protocol::answer::{Refusal, WouldStop};
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::TabChange;

use crate::as_shipped::middle_of_the_row;
use crate::holder_of_a_test::HolderOfATest;
use crate::menus_of_commands::{choose, click_secondarily, last_menu};
use crate::names::field;
use crate::pressed_keys::command;
use crate::typing::changes;
use crate::world::{World, tab, tabs};

const RENAME: &str = "이름 바꾸기";
const CLOSE: &str = "탭 닫기";
const ASKS_BEFORE_IT_CLOSES: &str = "탭을 닫을까요? 에이전트의 작업이 중단되고, 되돌릴 수 없어요";

fn with_the_menu_of_the_third_row() -> World {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(3)));
    let third = middle_of_the_row(&world, "탭 3");
    world.forget();
    click_secondarily(&mut world, third);
    world
}

fn closes_the_third() -> TabChange {
    TabChange::Close {
        tab: TabNumber(3),
        is_confirmed: false,
    }
}

#[test]
fn a_secondary_click_on_a_row_offers_to_rename_and_to_close_its_tab() {
    let world = with_the_menu_of_the_third_row();
    assert_eq!(last_menu(&world), Some(vec![RENAME, CLOSE]));
    assert_eq!(world.shown_tab(), Some(1));
}

#[test]
fn the_chosen_new_name_is_given_in_the_row_of_the_menu() {
    let mut world = with_the_menu_of_the_third_row();
    choose(&mut world, RENAME);
    let field = field(&world).unwrap();
    assert_eq!(field.selected, "탭 3");
    assert_eq!(world.shown_tab(), Some(1));
}

#[test]
fn the_chosen_closing_closes_the_tab_of_the_menu() {
    let mut world = with_the_menu_of_the_third_row();
    choose(&mut world, CLOSE);
    assert_eq!(changes(&world), [&closes_the_third()]);
    world.tell_the_tabs(tabs(2));
    world.holder.accept_the_last();
    world.settle();
    assert_eq!(world.shown_tab(), Some(1));
}

#[test]
fn a_closing_from_the_menu_asks_first_when_the_agent_works() {
    let mut world = with_the_menu_of_the_third_row();
    choose(&mut world, CLOSE);
    let needs_an_answer = Refusal::NeedsConfirmation(WouldStop::TheAgent);
    world.holder.refuse_the_last(needs_an_answer);
    world.settle();
    assert!(world.labels().contains(&ASKS_BEFORE_IT_CLOSES));
}

#[test]
fn a_menu_whose_tab_was_closed_closes_no_other_tab() {
    let mut world = with_the_menu_of_the_third_row();
    world.tell_the_tabs(tabs(2));
    choose(&mut world, CLOSE);
    for change in changes(&world) {
        assert_eq!(*change, closes_the_third());
    }
}

fn beside(point: Point, down: f32) -> Point {
    Point {
        y: point.y + down,
        ..point
    }
}

fn drag((world, from): (&mut World, &str), to: Point) {
    let from = middle_of_the_row(world, from);
    world.press_at(1, (from, &[]));
    world.drag_to((to, &[]));
    world.let_go_at(1, (to, &[]));
}

#[test]
fn a_dragged_row_takes_its_tab_to_its_new_place() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(4)));
    world.press_and_let_go(command("2"));
    world.forget();
    let upper_half_of_the_second = beside(middle_of_the_row(&world, "탭 2"), -10.0);

    drag((&mut world, "탭 4"), upper_half_of_the_second);

    let to_the_second_place = TabChange::Move {
        tab: TabNumber(4),
        place_from_1: 2,
    };
    assert_eq!(changes(&world), [&to_the_second_place]);
    world.tell_the_tabs([1, 4, 2, 3].map(tab).into());
    world.holder.accept_the_last();
    world.settle();
    assert_eq!(world.shown_tab(), Some(2));
}

#[test]
fn a_row_that_is_dragged_under_the_last_one_becomes_the_last() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(3)));
    world.forget();
    let under_the_last = beside(middle_of_the_row(&world, "탭 3"), 30.0);

    drag((&mut world, "탭 1"), under_the_last);

    let to_the_end = TabChange::Move {
        tab: TabNumber(1),
        place_from_1: 3,
    };
    assert_eq!(changes(&world), [&to_the_end]);
}
