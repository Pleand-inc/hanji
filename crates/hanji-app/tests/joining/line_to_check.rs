#![cfg(test)]

use hanji_configuration::pipe::elements::Element;
use hanji_configuration::pipe::shape::Point;
use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::{End, State, Status, StatusRecord};

use crate::as_shipped::{click_the_button, middle_of};
use crate::holder_of_a_test::terminal;
use crate::pressed_keys::command;
use crate::settings::shown::{are_open, press_the_key_of_the_settings, started_with};
use crate::world::{World, tab, tabs};

const START_OF_THE_LINE: &str = "확인할 탭";
const ONE_TO_CHECK: &str = "확인할 탭 1개";

fn with_the_statuses(tabs: Vec<Tab>, statuses: &[(u64, Status)]) -> World {
    let mut world = started_with(tabs, &[]);
    for (tab, status) in statuses {
        report(&mut world, (*tab, *status));
    }
    world
}

fn report(world: &mut World, (tab, status): (u64, Status)) {
    let record = StatusRecord {
        status,
        ..World::record()
    };
    world.report(tab * 10, record);
}

fn element(world: &World, start: &str) -> Option<Element> {
    let mut elements = world.elements().iter();
    let found = elements.find(|element| element.label.starts_with(start));
    found.cloned()
}

fn line_to_check(world: &World) -> Option<String> {
    element(world, START_OF_THE_LINE).map(|element| element.label)
}

fn place_of_the_line(world: &World) -> Point {
    middle_of(element(world, START_OF_THE_LINE).unwrap().area)
}

#[test]
fn a_press_on_the_line_shows_the_next_tab_to_check_and_counts_the_others() {
    let waiting = [1, 3, 4].map(|tab| (tab, Status::Blocked));
    let mut world = with_the_statuses(tabs(4), &waiting);
    world.press_and_let_go(command("2"));
    assert_eq!(world.shown_tab(), Some(2));

    click_the_button(&mut world, "확인할 탭 3개");

    assert_eq!(world.shown_tab(), Some(3));
    assert_eq!(line_to_check(&world).unwrap(), "확인할 탭 2개");
}

#[test]
fn a_second_press_at_the_place_of_the_line_goes_on_showing_the_last_tab_to_check() {
    let mut world = with_the_statuses(tabs(2), &[(2, Status::Done)]);
    assert_eq!(line_to_check(&world).unwrap(), ONE_TO_CHECK);
    let place = place_of_the_line(&world);

    for press in ["first", "second"] {
        world.click(1, (place, &[]));

        assert_eq!(world.shown_tab(), Some(2), "{press}");
        assert_eq!(line_to_check(&world), None, "{press}");
    }
}

#[test]
fn a_press_at_the_place_of_the_line_shows_no_other_tab_while_no_other_asks() {
    let looked_at = [4, 5].map(|number| Tab {
        last_report_was_seen: true,
        ..tab(number)
    });
    let all = [tabs(3), looked_at.into()].concat();
    let statuses = [
        (1, Status::Blocked),
        (2, Status::Blocked),
        (3, Status::Idle),
        (5, Status::Done),
    ];
    let mut world = with_the_statuses(all, &statuses);
    let ended = State::Ended(End::Status(0));
    world.holder.set_the_terminal(terminal(40, ended));
    world.settle();
    assert_eq!(line_to_check(&world).unwrap(), ONE_TO_CHECK);
    let place = place_of_the_line(&world);

    report(&mut world, (2, Status::Working));

    assert_eq!(line_to_check(&world), None);
    world.click(1, (place, &[]));
    assert_eq!(world.shown_tab(), Some(1));
}

#[test]
fn the_tab_behind_the_settings_is_not_counted() {
    let mut world = started_with(tabs(3), &[]);
    world.press_and_let_go(command("2"));
    press_the_key_of_the_settings(&mut world);
    assert!(are_open(&world));

    report(&mut world, (2, Status::Done));

    assert!(element(&world, "탭 2, 완료").is_some());
    assert_eq!(line_to_check(&world), None);

    report(&mut world, (3, Status::Done));

    assert_eq!(line_to_check(&world).unwrap(), ONE_TO_CHECK);
}

#[test]
fn a_press_on_the_line_brings_a_row_out_of_sight_into_sight() {
    let row = "탭 60, 확인 필요";
    let mut world = with_the_statuses(tabs(64), &[(60, Status::Blocked)]);
    assert!(element(&world, "탭 1").is_some());
    assert!(element(&world, row).is_none());

    click_the_button(&mut world, ONE_TO_CHECK);

    assert_eq!(world.shown_tab(), Some(60));
    let shown = element(&world, row).unwrap().area;
    let under_the_rows = element(&world, "설정").unwrap().area;
    assert!(shown.y + shown.height <= under_the_rows.y);
}
