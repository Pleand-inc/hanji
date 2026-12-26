#![cfg(test)]

use hanji_configuration::pipe::elements::ElementKind;
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::{Mouse, MousePhase, Told};
use hanji_protocol::answer::Refusal;
use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::{Status, StatusRecord};
use hanji_protocol::viewer::FromViewer;

use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::command;
use crate::world::{World, cell, row_of_the_list, tab, tabs};

const TOP_OF_THE_LIST: f32 = 30.0;
const BOTTOM_OF_THE_LIST: f32 = 600.0;
const ROWS_OF_THE_LIST: f32 = 28.5;

fn with_40_tabs() -> World {
    let more = r#"
      (bind-key "cmd+9" 'show 40)
      (bind-key "cmd+8" 'show 29)
      (bind-key "cmd+7" 'show 20)"#;
    World::with(HolderOfATest::with(tabs(40)), more)
}

pub fn entries(world: &World) -> Vec<(&str, f32, f32)> {
    world
        .elements()
        .iter()
        .filter(|element| matches!(element.kind, ElementKind::EntryOfAList { .. }))
        .map(|element| {
            let end = element.area.y + element.area.height;
            (element.label.as_str(), element.area.y, end)
        })
        .collect()
}

fn first_entry(world: &World) -> (&str, f32) {
    let (label, start, _) = entries(world)[0];
    (label, start)
}

fn last_entry(world: &World) -> (&str, f32) {
    let (label, _, end) = *entries(world).last().unwrap();
    (label, end)
}

fn turn_the_list(world: &mut World, rows_back: f32) {
    world.turn_the_wheel(rows_back, (row_of_the_list(3), &[]));
}

fn is_edited(world: &World) -> bool {
    world.session.app.a_question_or_field_takes_the_keys
}

#[test]
fn the_wheel_moves_the_list_under_the_pointer_between_its_ends() {
    let mut world = with_40_tabs();
    turn_the_list(&mut world, -5.0);
    assert_eq!(first_entry(&world), ("탭 6", TOP_OF_THE_LIST));
    turn_the_list(&mut world, 2.0);
    assert_eq!(first_entry(&world), ("탭 4", TOP_OF_THE_LIST));
    turn_the_list(&mut world, -100.0);
    assert_eq!(last_entry(&world), ("탭 40", BOTTOM_OF_THE_LIST));
    turn_the_list(&mut world, 100.0);
    assert_eq!(first_entry(&world), ("탭 1", TOP_OF_THE_LIST));
    world.turn_the_wheel(-5.0, (cell(3, 3), &[]));
    assert_eq!(first_entry(&world), ("탭 1", TOP_OF_THE_LIST));
}

#[test]
fn a_list_keeps_its_place_after_a_status_and_goes_back_when_all_rows_fit() {
    let mut world = with_40_tabs();
    turn_the_list(&mut world, -5.0);
    let before: Vec<String> = world.labels().into_iter().map(str::to_owned).collect();
    world.report(
        70,
        StatusRecord {
            status: Status::Working,
            ..World::record()
        },
    );
    assert_eq!(world.labels(), before);
    world.tell_the_tabs(tabs(10));
    assert_eq!(first_entry(&world), ("탭 1", TOP_OF_THE_LIST));
    assert_eq!(entries(&world).len(), 10);
}

#[test]
fn the_list_moves_no_further_than_to_the_row_of_the_shown_tab() {
    let mut world = with_40_tabs();
    world.press_and_let_go(command("8"));
    assert_eq!(last_entry(&world), ("탭 29", BOTTOM_OF_THE_LIST));
    let (first, _) = first_entry(&world);
    assert_eq!(first, "탭 1");
    turn_the_list(&mut world, ROWS_OF_THE_LIST);
    turn_the_list(&mut world, -5.0);
    let before = ("탭 6", TOP_OF_THE_LIST);
    assert_eq!(first_entry(&world), before);
    world.press_and_let_go(command("7"));
    assert_eq!(world.shown_tab(), Some(20));
    assert_eq!(first_entry(&world), before);
    world.press_and_let_go(command("9"));
    assert_eq!(last_entry(&world), ("탭 40", BOTTOM_OF_THE_LIST));
}

#[test]
fn a_press_and_a_release_on_one_row_show_its_tab() {
    let mut world = World::of(tabs(3));
    world.press_at(1, (row_of_the_list(1), &[]));
    world.let_go_at(1, (cell(3, 3), &[]));
    assert_eq!(world.shown_tab(), Some(1));
    world.click(1, (row_of_the_list(1), &[]));
    assert_eq!(world.shown_tab(), Some(2));
}

#[test]
fn a_row_that_came_under_a_held_button_runs_nothing() {
    let mut world = World::of(tabs(3));
    world.press_at(1, (row_of_the_list(1), &[]));
    world.tell_the_tabs(vec![tab(2), tab(3)]);
    let shown = world.shown_tab();
    world.let_go_at(1, (row_of_the_list(1), &[]));
    assert_eq!(world.shown_tab(), shown);
    assert_ne!(shown, Some(3));
}

#[test]
fn a_row_that_was_built_again_under_a_held_button_shows_its_tab() {
    let mut world = World::of(tabs(3));
    world.press_at(1, (row_of_the_list(1), &[]));
    world.report(
        30,
        StatusRecord {
            status: Status::Working,
            ..World::record()
        },
    );
    world.let_go_at(1, (row_of_the_list(1), &[]));
    assert_eq!(world.shown_tab(), Some(2));
}

pub fn click_at(world: &mut World, (point, milliseconds): (Point, u64)) {
    for phase in [MousePhase::Press, MousePhase::Release] {
        let mouse = world.mouse((phase, 1), point);
        world.tell(Told::Mouse(Mouse {
            milliseconds,
            ..mouse
        }));
    }
}

#[test]
fn a_second_click_on_a_row_within_the_time_edits_the_name() {
    let mut world = World::of(tabs(3));
    click_at(&mut world, (row_of_the_list(1), 1_000));
    assert_eq!(world.shown_tab(), Some(2));
    assert!(!is_edited(&world));
    click_at(&mut world, (row_of_the_list(1), 1_400));
    assert!(is_edited(&world));
}

#[test]
fn two_clicks_apart_in_time_or_place_edit_no_name() {
    for (place, milliseconds) in [(1, 1_501), (2, 1_100)] {
        let mut world = World::of(tabs(3));
        click_at(&mut world, (row_of_the_list(1), 1_000));
        click_at(&mut world, (row_of_the_list(place), milliseconds));
        assert_eq!(world.shown_tab(), Some(u64::from(place) + 1));
        assert!(!is_edited(&world));
    }
}

#[test]
fn a_node_without_a_command_for_a_double_click_takes_each_click() {
    let mut world = World::of(tabs(1));
    world.forget();
    let on_the_tab_bar = Point { x: 20.0, y: 10.0 };
    click_at(&mut world, (on_the_tab_bar, 1_000));
    world.holder.refuse_the_last(Refusal::TooManyTabs);
    world.settle();
    click_at(&mut world, (on_the_tab_bar, 1_100));
    let asks = |message: &&FromViewer| matches!(message, FromViewer::ChangeTabs(_));
    assert_eq!(world.holder.heard.iter().filter(asks).count(), 2);
}

#[test]
fn a_longer_name_moves_no_other_row() {
    let mut world = World::of(tabs(3));
    let places = |world: &World| -> Vec<(f32, f32)> {
        let entries = entries(world);
        entries
            .iter()
            .map(|(_, start, end)| (*start, *end))
            .collect()
    };
    let before = places(&world);
    let longer = Tab {
        name: "로그인 화면을 고치는 일과 그 뒤의 일".to_owned(),
        ..tab(2)
    };
    world.tell_the_tabs(vec![tab(1), longer, tab(3)]);
    assert_eq!(places(&world), before);
}
