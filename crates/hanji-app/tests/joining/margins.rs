#![cfg(test)]

use hanji_configuration::pipe::elements::ElementKind;
use hanji_configuration::pipe::picture::Item;
use hanji_configuration::pipe::shape::{Area, Point};
use hanji_configuration::pipe::told::Modifier;
use hanji_protocol::look::{Color, Look};
use hanji_protocol::row::{Cell, Row, Style};

use crate::configurations::{save, that_reads_again};
use crate::drawn::{cursors, last_picture};
use crate::holder_of_a_test::HolderOfATest;
use crate::links::{linked, underlines_a_link};
use crate::quick_terminal::opened::{SHELL, hidden, holder_that_starts_the_shell, show};
use crate::rooms::{new_rooms, rooms_of_the_shown};
use crate::world::{LONGEST_WAIT_FOR_THE_ELEMENTS, World, cell, tab, tabs, with_a_drawer};

const LIST_AS_SHIPPED: f32 = 240.0;
const MARGIN_AS_SHIPPED: f32 = 8.0;
const LIST_OF_A_TEST: f32 = 200.0;

fn first_cells(world: &World) -> Vec<Point> {
    let cursors = cursors(last_picture(world)).into_iter();
    cursors.map(|(point, ..)| point).collect()
}

fn areas_told_to_a_screen_reader(world: &World) -> Vec<Area> {
    let told = world.told_elements().iter();
    told.filter(|held| matches!(held.kind, ElementKind::Terminal(_)))
        .map(|held| held.area)
        .collect()
}

fn coloured_row(columns: usize) -> Row {
    let style = Style {
        look: Look {
            background: Color::OfThePalette(1),
            ..Look::default()
        },
        link: None,
    };
    let mut row = Row::default();
    for _ in 0..columns {
        row.add(Cell::OneCell('a'), style);
    }
    row
}

#[test]
fn the_pointer_in_the_right_margin_is_on_the_last_letter() {
    let mut world = that_reads_again(tabs(1));
    save(&mut world, "(set-options! :window-padding-x 20)");
    world.show_rows(10, vec![linked(&"a".repeat(56), "https://example.org/a")]);
    let place = world.area_of_the_terminal(0);
    let in_the_margin = Point {
        x: place.x + place.width - 5.0,
        ..cell(0, 0)
    };
    world.move_to((in_the_margin, &[Modifier::Command]));
    assert!(underlines_a_link(&world));
}

#[test]
fn a_coloured_row_leaves_the_margins_free() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(1)));
    world.show_rows(10, vec![coloured_row(54)]);
    let place = world.area_of_the_terminal(0);
    let in_the_first_row = last_picture(&world).items.iter().filter_map(|item| {
        if let Item::Fill { area, .. } = item
            && area.x >= place.x
            && area.y < 1.0
        {
            Some((area.x, area.width))
        } else {
            None
        }
    });
    let drawn: Vec<(f32, f32)> = in_the_first_row.collect();
    assert_eq!(drawn, [(place.x + MARGIN_AS_SHIPPED, 540.0)]);
}

#[test]
fn an_agent_and_its_drawer_stand_apart_from_the_list_as_shipped() {
    let mut world = World::as_shipped(HolderOfATest::with(vec![with_a_drawer(tab(1))]));
    world.show(10, &["a"]);
    world.show(11, &["a"]);
    let corners = [0, 1].map(|place| Point {
        x: LIST_AS_SHIPPED + MARGIN_AS_SHIPPED,
        y: world.area_of_the_terminal(place).y,
    });
    assert_eq!(first_cells(&world), corners);
    let columns = rooms_of_the_shown(&world).into_iter();
    let columns: Vec<u16> = columns.map(|(_, columns, _)| columns).collect();
    assert_eq!(columns, [54, 54]);
}

#[test]
fn a_screen_reader_finds_the_letters_beside_the_margin() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(1)));
    world.show(10, &["a"]);
    world.wait(LONGEST_WAIT_FOR_THE_ELEMENTS);
    let place = world.area_of_the_terminal(0);
    let cells = Area {
        x: place.x + MARGIN_AS_SHIPPED,
        width: place.width - 2.0 * MARGIN_AS_SHIPPED,
        ..place
    };
    assert_eq!(areas_told_to_a_screen_reader(&world), [cells]);
}

#[test]
fn the_quick_terminal_stands_apart_from_its_edge() {
    for (user, x, columns) in [
        ("", 8.0, 58),
        ("(set-options! :window-padding-x 20)", 20.0, 56),
    ] {
        let mut world = hidden(holder_that_starts_the_shell(), user);
        show(&mut world);
        world.show(SHELL, &["$"]);
        assert_eq!(first_cells(&world), [Point { x, y: 0.0 }]);
        let last = rooms_of_the_shown(&world).pop();
        assert_eq!(last.map(|(_, told, _)| told), Some(columns));
    }
}

#[test]
fn a_saved_margin_moves_the_text_and_tells_the_columns_that_fit() {
    let mut world = that_reads_again(tabs(1));
    world.show(10, &["a"]);
    world.forget();
    save(&mut world, "(set-options! :window-padding-x 20)");
    assert_eq!(first_cells(&world)[0].x, LIST_OF_A_TEST + 20.0);
    save(&mut world, "(set-options! :window-padding-x 0)");
    assert_eq!(first_cells(&world)[0].x, LIST_OF_A_TEST);
    let columns = new_rooms(&world).into_iter();
    let columns: Vec<u16> = columns.map(|(_, columns, _)| columns).collect();
    assert_eq!(columns, [56, 60]);
}

#[test]
fn a_drag_from_the_margin_selects_from_the_first_letter() {
    let mut world = that_reads_again(tabs(1));
    save(&mut world, "(set-options! :window-padding-x 20)");
    world.show(10, &["one", "two", "three four"]);
    world.forget();
    let in_the_row = cell(0, 2);
    let in_the_margin = Point {
        x: LIST_OF_A_TEST + 1.0,
        ..in_the_row
    };
    let on_the_fifth_letter = Point {
        x: LIST_OF_A_TEST + 20.0 + 49.0,
        ..in_the_row
    };
    world.press_at(1, (in_the_margin, &[]));
    world.drag_to((on_the_fifth_letter, &[]));
    world.let_go_at(1, (on_the_fifth_letter, &[]));
    assert_eq!(world.copied(), ["three"]);
}
