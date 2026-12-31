#![cfg(test)]

use hanji_configuration::pipe::picture::Item;
use hanji_configuration::pipe::shape::Area;
use hanji_protocol::answer::Records;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::tabs::Tab;

use crate::drawn::{
    LIST_THAT_MARKS_THE_SHOWN_TAB, MARKED, PLAIN_WINDOW, area, described, fills_of, last_picture,
    opaque, pictures,
};
use crate::holder_of_a_test::AnswerToAShow;
use crate::pressed_keys::command;
use crate::world::{World, cell, row_of_the_list, tab, tabs, with_a_drawer};

const LEFT_EDGE_OF_THE_TERMINALS: f32 = 200.0;
const TEN_MILLISECONDS_FOR_HALF_A_SECOND: usize = 50;

fn items(world: &World) -> Vec<Item> {
    last_picture(world).items.clone()
}

fn half_a_second_passes(world: &mut World) {
    for _ in 0..TEN_MILLISECONDS_FOR_HALF_A_SECOND {
        world.wait(10);
    }
}

fn areas_of_the_terminals(items: &[Item]) -> Vec<Area> {
    items
        .iter()
        .filter_map(|item| {
            if let Item::Clip(area) = item {
                (area.x >= LEFT_EDGE_OF_THE_TERMINALS).then_some(*area)
            } else {
                None
            }
        })
        .collect()
}

fn whole_result_after(world: &World, before: &[Item]) -> Vec<Item> {
    let whole = items(world);
    assert_ne!(whole, before);
    let mut after = pictures(world)
        .into_iter()
        .skip_while(|picture| picture.items == before);
    assert!(after.all(|picture| picture.items == whole));
    whole
}

#[test]
fn an_opened_drawer_has_its_height_and_its_colours_in_its_first_picture() {
    let mut world = World::of(tabs(1));
    world.cursor = (2, 0);
    world.show(10, &["agent"]);
    let before = items(&world);
    assert_eq!(areas_of_the_terminals(&before).len(), 1);
    world.forget();
    world.holder.answers_a_show_with = AnswerToAShow::ScreensWithOutput;
    world.press_and_let_go(command("j"));
    world.tell_the_tabs(vec![with_a_drawer(tab(1))]);
    world.show(11, &["drawer"]);
    half_a_second_passes(&mut world);
    let whole = whole_result_after(&world, &before);
    let areas = areas_of_the_terminals(&whole);
    assert_eq!(areas, [0, 1].map(|place| world.area_of_the_terminal(place)));
    assert!(areas[1].height >= 220.0);
    let colors_in_the_drawer = whole.iter().filter_map(|item| {
        if let Item::Cells { point, color, .. } = item {
            (point.y >= areas[1].y).then_some(*color)
        } else {
            None
        }
    });
    let colors: Vec<_> = colors_in_the_drawer.collect();
    assert_eq!(colors, [opaque(1, 1, 1)]);
}

#[test]
fn a_closed_drawer_is_gone_in_one_picture() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.show(10, &["agent"]);
    world.show(11, &["drawer"]);
    let before = items(&world);
    assert_eq!(areas_of_the_terminals(&before).len(), 2);
    world.forget();
    world.press_and_let_go(command("k"));
    let closed = Tab {
        drawer_is_open: false,
        ..with_a_drawer(tab(1))
    };
    world.tell_the_tabs(vec![closed]);
    half_a_second_passes(&mut world);
    let whole = whole_result_after(&world, &before);
    let areas = areas_of_the_terminals(&whole);
    assert_eq!(areas, [world.area_of_the_terminal(0)]);
    assert!(areas[0].height >= 560.0);
}

#[test]
fn a_tab_outside_the_view_of_the_list_is_shown_with_its_row_in_one_picture() {
    let parts = [PLAIN_WINDOW, "(row)", LIST_THAT_MARKS_THE_SHOWN_TAB];
    let mut world = described((tabs(40), ""), parts);
    world.show(10, &["first"]);
    let before = items(&world);
    let last_row = area((0.0, 580.0), (200.0, 20.0));
    assert_ne!(fills_of(last_picture(&world), last_row), [MARKED]);
    world.forget();
    world.holder.answers_a_show_with = AnswerToAShow::ScreensWithOutput;
    world.press_and_let_go(command("3"));
    world.show(400, &["last"]);
    half_a_second_passes(&mut world);
    whole_result_after(&world, &before);
    assert_eq!(world.shown_tab(), Some(40));
    assert_eq!(world.rows_shown(0)[0], "last");
    assert_eq!(fills_of(last_picture(&world), last_row), [MARKED]);
}

#[test]
fn a_notice_leaves_everything_below_it_as_it_was() {
    let mut world = World::of(tabs(2));
    world.show(10, &["word"]);
    let before = items(&world);
    world.holder.tell(&FromHolder::Records(Records::NotSaved));
    world.settle();
    let after = items(&world);
    let (as_before, of_the_notice) = after.split_at(before.len());
    assert_eq!(as_before, before);
    let [
        Item::Fill { area: covered, .. },
        Item::Label { area: written, .. },
    ] = of_the_notice
    else {
        panic!("{of_the_notice:?} is no notice");
    };
    assert_eq!(world.area_of_the_notice(), Some(*covered));
    assert!(covered.y < written.y);
    assert!(written.y + written.height < covered.y + covered.height);
}

#[test]
fn a_row_has_its_other_colour_under_the_pointer_alone_and_nothing_moves() {
    let mut world = World::of(tabs(2));
    world.show(10, &["word"]);
    let before = items(&world);
    let elements = world.elements().to_vec();
    world.move_to((row_of_the_list(1), &[]));
    let row = area((0.0, 50.0), (200.0, 20.0));
    let color = opaque(0x33, 0x44, 0x55);
    assert_eq!(fills_of(last_picture(&world), row), [color]);
    let mut without_the_colour = items(&world);
    without_the_colour.retain(|item| !matches!(item, Item::Fill { area, .. } if *area == row));
    assert_eq!(without_the_colour, before);
    assert_eq!(world.elements(), elements);
    world.move_to((cell(3, 3), &[]));
    assert_eq!(items(&world), before);
    assert_eq!(world.elements(), elements);
}
