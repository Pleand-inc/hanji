#![cfg(test)]

use hanji_configuration::pipe::elements::Element;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::picture::{Field, Item};
use hanji_configuration::pipe::shape::Area;
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::TabChange;
use hanji_protocol::terminal::{Status, StatusRecord};
use hanji_protocol::viewer::FromViewer;

use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::{ENTER, ESCAPE, command, named};
use crate::world::{World, cell, row_of_the_list, tab, tabs, with_a_drawer};

const WINDOW_WITH_A_LIST_FOR_ONE_TAB: &str = "
(row (when (= (length (get view :tabs)) 1) (agent-list :width 200))
     (agent-terminal :grow 1))";

pub fn field(world: &World) -> Option<&Field> {
    let last = world.orders.iter().rev().find_map(|order| {
        if let Order::Draw { picture, .. } = order {
            Some(picture)
        } else {
            None
        }
    })?;
    last.items.iter().find_map(|item| {
        if let Item::Field(field) = item {
            Some(field)
        } else {
            None
        }
    })
}

pub fn names_asked_for(world: &World) -> Vec<&str> {
    world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::ChangeTabs(asked) = message
                && let TabChange::Name { name, .. } = &asked.change
            {
                Some(name.as_str())
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn the_field_stands_in_the_place_of_the_name_in_the_list() {
    let mut world = World::of(tabs(3));
    let rows = world.elements().to_vec();
    world.press_and_let_go(command("2"));
    world.press_and_let_go(command("r"));
    let field = field(&world).unwrap();
    assert_eq!(field.selected, "탭 2");
    assert!(field.area.holds(row_of_the_list(1)));
    let areas =
        |elements: &[Element]| -> Vec<Area> { elements.iter().map(|held| held.area).collect() };
    assert_eq!(areas(world.elements()), areas(&rows));
}

#[test]
fn the_list_scrolls_to_the_field() {
    let more = r#"(bind-key "cmd+9" 'rename 40)"#;
    let mut world = World::with(HolderOfATest::with(tabs(40)), more);
    world.press_and_let_go(command("9"));
    let area = field(&world).unwrap().area;
    assert!(area.y + area.height <= 600.0);
}

#[test]
fn a_field_keeps_its_text_when_a_status_changes() {
    let mut world = World::of(tabs(2));
    world.forget();
    world.press_and_let_go(command("r"));
    world.type_text("ab");
    world.report(
        20,
        StatusRecord {
            status: Status::Working,
            ..World::record()
        },
    );
    world.type_text("c");
    world.press_and_let_go(named(ENTER));
    assert_eq!(names_asked_for(&world), ["abc"]);
}

#[test]
fn a_field_without_a_text_that_shows_its_name_is_closed() {
    let holder = HolderOfATest::with(tabs(1));
    let mut world = World::with_the_window(holder, WINDOW_WITH_A_LIST_FOR_ONE_TAB);
    world.forget();
    world.press_and_let_go(command("r"));
    world.type_text("a");
    assert!(field(&world).is_some());
    world.tell_the_tabs(tabs(2));
    assert_eq!(field(&world), None);
    world.type_text("b");
    assert_eq!(names_asked_for(&world), [""; 0]);
    assert_eq!(world.typed(10), "b");
}

#[test]
fn escape_and_a_click_elsewhere_save_no_name() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.forget();
    for ends_with_a_key in [true, false] {
        world.press_and_let_go(command("r"));
        world.type_text("a");
        if ends_with_a_key {
            world.press_and_let_go(named(ESCAPE));
        } else {
            world.click(1, (cell(1, 1), &[]));
        }
        assert_eq!(field(&world), None);
    }
    assert_eq!(names_asked_for(&world), [""; 0]);
    assert_eq!(world.typed(10), "");
}

#[test]
fn the_field_of_a_tab_that_is_gone_is_closed_and_no_other_tab_gets_its_text() {
    let mut world = World::of(tabs(2));
    world.forget();
    world.press_and_let_go(command("r"));
    world.type_text("abc");
    world.tell_the_tabs(vec![tab(2)]);
    assert_eq!(field(&world), None);
    assert_eq!(world.session.shown_tab(), Some(TabNumber(2)));
    world.press_and_let_go(named(ENTER));
    assert_eq!(names_asked_for(&world), [""; 0]);
    assert_eq!(world.typed(20), "\r");
}
