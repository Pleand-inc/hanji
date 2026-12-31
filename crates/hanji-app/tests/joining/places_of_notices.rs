#![cfg(test)]

use hanji_configuration::pipe::shape::Area;
use hanji_configuration::pipe::told::Modifier;
use hanji_protocol::answer::Records;
use hanji_protocol::holder::FromHolder;

use crate::drawn::{labels, last_picture};
use crate::elsewhere::world_with_others::{AT_WORK, WorldWithOthers};
use crate::finding::searched::{
    HEIGHT_OF_THE_BAR, ROWS_OF_THE_HISTORY, find, with_the_output, with_the_rows,
};
use crate::pressed_keys::{ESCAPE, named};
use crate::settings::shown::{press_the_key_of_the_settings, started_with};
use crate::world::{ROWS, World, cell, row_of, tab, tabs, with_a_drawer};

const COMMAND: &[Modifier] = &[Modifier::Command];
const LAST_ROW: u16 = ROWS - 1;

fn tell_that_the_tabs_are_not_saved(world: &mut World) {
    world.holder.tell(&FromHolder::Records(Records::NotSaved));
    world.settle();
}

fn with_the_cursor_in(row: u16) -> World {
    let mut world = World::of(tabs(1));
    world.cursor = (row, 0);
    world.show(10, &["a"]);
    world
}

fn below_the_top_of(place: Area, world: &World) -> f32 {
    world.area_of_the_notice().unwrap().y - place.y
}

fn above_the_end_of(place: Area, world: &World) -> f32 {
    let area = world.area_of_the_notice().unwrap();
    place.y + place.height - area.y - area.height
}

fn with_an_address_in(row: u16) -> World {
    let mut rows = vec![row_of("a"); usize::from(ROWS)];
    if let Some(held) = rows.get_mut(usize::from(row)) {
        *held = row_of("https://example.org/a");
    }
    with_the_rows(rows)
}

fn area_of_the_address(world: &World) -> Area {
    let mut labels = labels(last_picture(world)).into_iter();
    let found = labels.find(|(_, text)| *text == "https://example.org/a");
    found.unwrap().0
}

#[test]
fn a_notice_stands_in_the_middle_of_the_terminals_and_not_of_the_window() {
    let mut world = with_the_cursor_in(20);
    tell_that_the_tabs_are_not_saved(&mut world);
    let place = world.area_of_the_terminal(0);
    let area = world.area_of_the_notice().unwrap();
    let left = area.x - place.x;
    let right = place.width - left - area.width;
    assert!((left - right).abs() <= 1.0, "{left} {right}");
    assert_eq!(below_the_top_of(place, &world), 8.0);
}

#[test]
fn a_notice_stands_beside_the_find_bar_on_the_side_of_the_bar() {
    let mut world = with_the_output(&[(1_020, "error")], ROWS_OF_THE_HISTORY);
    world.cursor = (20, 0);
    find(&mut world, "error");
    tell_that_the_tabs_are_not_saved(&mut world);
    let place = world.area_of_the_terminal(0);
    assert_eq!(below_the_top_of(place, &world), HEIGHT_OF_THE_BAR + 8.0);

    let mut world = with_the_output(&[(0, "error")], ROWS_OF_THE_HISTORY);
    find(&mut world, "error");
    assert_eq!(
        world.session.app.place_of_the_notices,
        Some(Area {
            height: place.height - HEIGHT_OF_THE_BAR,
            ..place
        })
    );
}

#[test]
fn a_notice_looks_at_the_cursor_of_the_terminal_that_has_the_keyboard() {
    for the_drawer_has_the_keyboard in [true, false] {
        let mut world = World::of(vec![with_a_drawer(tab(1))]);
        world.show(10, &["a"]);
        world.show(11, &["a"]);
        if the_drawer_has_the_keyboard {
            world.click(1, (world.in_the_drawer(0, 3), &[]));
        }
        tell_that_the_tabs_are_not_saved(&mut world);
        let of_the_agent = world.area_of_the_terminal(0);
        let stands_at_the_top = below_the_top_of(of_the_agent, &world) < 9.0;
        assert_eq!(stands_at_the_top, the_drawer_has_the_keyboard);
    }
}

#[test]
fn a_notice_stands_at_the_lower_edge_while_the_settings_are_open() {
    let mut world = started_with(tabs(1), &[]);
    let place = world.area_of_the_terminal(0);
    world.cursor = (20, 0);
    world.show(10, &["a"]);
    tell_that_the_tabs_are_not_saved(&mut world);
    assert_eq!(below_the_top_of(place, &world), 8.0);
    press_the_key_of_the_settings(&mut world);
    assert_eq!(above_the_end_of(place, &world), 8.0);
    world.press_and_let_go(named(ESCAPE));
    assert_eq!(below_the_top_of(place, &world), 8.0);
}

#[test]
fn a_notice_stands_at_the_lower_edge_while_the_panel_for_other_computers_is_open() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let place = others.world.area_of_the_terminal(0);
    others.world.cursor = (20, 0);
    others.world.show(10, &["a"]);
    tell_that_the_tabs_are_not_saved(&mut others.world);
    assert_eq!(below_the_top_of(place, &others.world), 8.0);
    others.open_the_list();
    assert_eq!(above_the_end_of(place, &others.world), 8.0);
    others.world.press_and_let_go(named(ESCAPE));
    assert_eq!(below_the_top_of(place, &others.world), 8.0);
}

#[test]
fn the_address_of_a_link_stands_at_the_left_of_the_edge_without_the_pointer() {
    for (row, is_at_the_lower_edge) in [(0, true), (LAST_ROW, false)] {
        let mut world = with_an_address_in(row);
        world.move_to((cell(3, row), COMMAND));
        let place = world.area_of_the_terminal(0);
        let area = area_of_the_address(&world);
        assert_eq!(area.x, place.x + 8.0);
        let edge = if is_at_the_lower_edge {
            place.y + place.height - area.height
        } else {
            place.y
        };
        assert_eq!(area.y, edge);
    }
}

#[test]
fn the_address_of_a_link_leaves_the_find_bar_to_be_read() {
    let mut world = with_an_address_in(LAST_ROW);
    find(&mut world, "example");
    world.move_to((cell(3, LAST_ROW), COMMAND));
    let place = world.area_of_the_terminal(0);
    assert_eq!(area_of_the_address(&world).y, place.y + HEIGHT_OF_THE_BAR);
}

#[test]
fn the_address_of_a_link_is_shown_beside_a_notice() {
    let mut world = with_an_address_in(0);
    world.cursor = (20, 0);
    tell_that_the_tabs_are_not_saved(&mut world);
    let notice = world.notice().map(str::to_owned);
    world.move_to((cell(3, 0), COMMAND));
    assert_eq!(world.notice(), notice.as_deref());
    assert_eq!(
        world.address_under_the_pointer(),
        Some("https://example.org/a")
    );
}
