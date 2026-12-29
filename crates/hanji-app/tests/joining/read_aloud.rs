#![cfg(test)]

use hanji_configuration::pipe::elements::{CellPlace, Element, ElementKind, TextOfATerminal};
use hanji_configuration::pipe::order::Order;
use hanji_protocol::terminal::{BlockedBy, State, Status, StatusRecord};

use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::command;
use crate::world::{World, cell, tab, tabs, with_a_drawer};

const LONGEST_WAIT_FOR_A_CHANGE: u64 = 1_000;

fn told_elements(world: &World) -> &[Element] {
    let elements = world.orders.iter().rev().find_map(|order| {
        if let Order::ShowElements(elements) = order {
            Some(elements)
        } else {
            None
        }
    });
    elements.unwrap()
}

fn terminals(world: &World) -> Vec<&TextOfATerminal> {
    told_elements(world)
        .iter()
        .filter_map(|element| {
            if let ElementKind::Terminal(terminal) = &element.kind {
                Some(terminal)
            } else {
                None
            }
        })
        .collect()
}

fn selected_entries(world: &World) -> Vec<&str> {
    world
        .elements()
        .iter()
        .filter(|element| element.kind == ElementKind::EntryOfAList { is_selected: true })
        .map(|element| element.label.as_str())
        .collect()
}

fn blocked() -> StatusRecord {
    StatusRecord {
        status: Status::Blocked,
        kind: Some(BlockedBy::Permission),
        ..World::record()
    }
}

#[test]
fn both_terminals_of_a_tab_are_read_and_the_focused_one_holds_the_focus() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.wait(LONGEST_WAIT_FOR_A_CHANGE);
    let focus = |world: &World| -> Vec<bool> {
        terminals(world)
            .iter()
            .map(|held| held.is_focused)
            .collect()
    };
    assert_eq!(focus(&world), [true, false]);
    world.click(1, (in_the_drawer, &[]));
    world.wait(LONGEST_WAIT_FOR_A_CHANGE);
    assert_eq!(focus(&world), [false, true]);
}

#[test]
fn a_selected_word_is_the_selected_range_of_its_terminal() {
    let mut world = World::of(tabs(1));
    world.cursor = (2, 1);
    world.show(10, &["a word"]);
    world.wait(LONGEST_WAIT_FOR_A_CHANGE);
    let range = |world: &World| {
        let terminal = terminals(world)[0];
        (terminal.start, terminal.end)
    };
    let at = |row, column| CellPlace { row, column };
    assert_eq!(range(&world), (at(2, 1), at(2, 1)));
    world.click(2, (cell(3, 0), &[]));
    world.wait(LONGEST_WAIT_FOR_A_CHANGE);
    assert_eq!(range(&world), (at(0, 2), at(0, 6)));
}

#[test]
fn a_terminal_is_read_with_the_rows_in_view() {
    let mut world = World::of(tabs(1));
    world.write_numbered_rows(10, 200);
    world.turn_the_wheel(40.0, (cell(1, 1), &[]));
    world.wait(LONGEST_WAIT_FOR_A_CHANGE);
    let rows = &terminals(&world)[0].rows;
    assert_eq!(rows.len(), 28);
    assert_eq!(world.rows_shown(0)[0], "row 160");
}

#[test]
fn the_entry_of_the_shown_tab_alone_is_selected() {
    let mut world = World::of(tabs(3));
    world.press_and_let_go(command("2"));
    assert_eq!(selected_entries(&world), ["탭 2"]);
    let kinds: Vec<&ElementKind> = world.elements().iter().map(|held| &held.kind).collect();
    assert!(kinds.contains(&&ElementKind::List));
    assert!(kinds.contains(&&ElementKind::Button));
}

#[test]
fn a_press_through_voiceover_shows_the_tab_as_a_click_does() {
    let mut world = World::of(tabs(3));
    let mut elements = world.elements().iter();
    let number = elements.find(|held| held.label == "탭 3").unwrap().number;
    world.press_an_element(number);
    assert_eq!(world.shown_tab(), Some(3));
}

#[test]
fn a_status_that_begins_to_ask_is_spoken_once() {
    let mut world = World::of(tabs(2));
    world.forget();
    world.report(20, blocked());
    assert_eq!(world.announced(), ["탭 2: 허락 필요"]);
    world.report(
        20,
        StatusRecord {
            count_at_the_last_report: 2,
            ..blocked()
        },
    );
    assert_eq!(world.announced().len(), 1);
}

#[test]
fn what_the_agents_asked_before_the_app_came_is_not_spoken() {
    let mut holder = HolderOfATest::with(tabs(1));
    let mut asking = crate::holder_of_a_test::terminal(10, State::Running);
    asking.records.push(blocked());
    holder.set_the_terminal(asking);
    assert_eq!(World::with(holder, "").announced(), [""; 0]);
}
