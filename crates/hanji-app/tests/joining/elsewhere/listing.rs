#![cfg(test)]

use hanji_configuration::pipe::order::{MenuLine, Order};
use hanji_configuration::pipe::shape::Point;
use hanji_protocol::closing::Reason;
use hanji_protocol::screen::{Modes, MouseReports};
use hanji_trust::GroupKind;

use super::device::{Device, Person};
use super::world_with_others::{AT_WORK, WorldWithOthers, record_founded_by};
use crate::menus::entry;
use crate::pressed_keys::command;
use crate::world::{cell, no_modes};

const OF_A_COLLEAGUE: &str = "지수의 맥";
const TITLE_OF_THE_LIST: &str = "컴퓨터 선택";
const SETTINGS_OF_THIS_COMPUTER: &str = "이 컴퓨터의 연결 설정";
const TOO_MANY_VIEWERS: &str = "한 번에 16곳에서 볼 수 있어요. 다른 창을 닫고 다시 시도해 주세요";

fn is_in_the_organization_of_a_colleague(others: &mut WorldWithOthers, more: &[Person]) {
    let colleague = Device::named(OF_A_COLLEAGUE, 90);
    let own = others.trust.own.clone();
    let people: Vec<&Person> = [&own].into_iter().chain(more).collect();
    others.trust.organization = Some(record_founded_by(
        &colleague,
        (GroupKind::Organization, &people),
    ));
    others.trust.tell_everything();
    others.steps(2);
}

fn place_of(labels: &[String], wanted: &str) -> usize {
    labels
        .iter()
        .position(|label| label.starts_with(wanted))
        .unwrap()
}

#[test]
fn the_list_holds_this_computer_first_and_each_member_under_its_group() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    is_in_the_organization_of_a_colleague(&mut others, &[]);
    others.open_the_list();
    let labels = others.panel();
    let places = [
        TITLE_OF_THE_LIST,
        "닫기",
        "이 컴퓨터",
        "내 기기",
        AT_WORK,
        "플랜드",
        OF_A_COLLEAGUE,
        SETTINGS_OF_THIS_COMPUTER,
    ]
    .map(|wanted| place_of(&labels, wanted));
    assert!(places.is_sorted(), "{labels:?}");
    assert_eq!(places[..3], [0, 1, 2]);
}

#[test]
fn the_menu_for_tabs_is_off_while_the_list_is_open() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    for title in ["새 탭", "다음 탭", "닫기"] {
        assert!(entry(&others.world, title).is_enabled, "{title}");
    }
    others.open_the_list();
    for title in ["새 탭", "다음 탭", "닫기"] {
        assert!(!entry(&others.world, title).is_enabled, "{title}");
    }
}

#[test]
fn a_computer_in_both_groups_stands_once_and_is_opened_as_an_own_device() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let at_work = others.computer(AT_WORK).device.person.clone();
    is_in_the_organization_of_a_colleague(&mut others, &[at_work]);
    others.open_the_list();
    let labels = others.panel();
    assert_eq!(labels.iter().filter(|label| *label == AT_WORK).count(), 1);
    assert!(place_of(&labels, AT_WORK) < place_of(&labels, "플랜드"));
    others.attach_to(AT_WORK);
}

#[test]
fn a_device_in_no_group_lists_this_computer_alone() {
    let mut others = WorldWithOthers::of(&[]);
    others.open_the_list();
    let labels = others.panel();
    assert_eq!(place_of(&labels, "이 컴퓨터. "), 2);
    assert_eq!(place_of(&labels, SETTINGS_OF_THIS_COMPUTER), 3);
}

#[test]
fn the_open_list_takes_the_keys_and_the_clicks_but_a_key_of_the_menu_runs_its_item() {
    let mut others = WorldWithOthers::of(&[]);
    others.world.use_modes(
        10,
        Modes {
            mouse: MouseReports::Presses,
            ..no_modes()
        },
    );
    let on_a_row_beside_the_list: (Point, &[_]) = (cell(55, 20), &[]);
    others.world.forget();
    others.world.type_text("a");
    others.world.click(1, on_a_row_beside_the_list);
    assert!(others.world.typed(10).len() > "a".len());

    others.open_the_list();
    others.world.type_text("b");
    others.world.click(1, on_a_row_beside_the_list);
    assert!(others.panel_shows(TITLE_OF_THE_LIST));
    others.world.press_and_let_go(command("q"));
    assert_eq!(others.world.typed(10), "");
    assert!(others.world.has_told(&Order::End));
}

#[test]
fn the_item_opens_the_list_beside_this_computer_and_beside_another() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.open_the_list();
    assert!(others.panel_shows(TITLE_OF_THE_LIST));
    assert_eq!(others.world.shown_tab(), Some(1));
    others.press("닫기");
    others.attach_to(AT_WORK);
    others.open_the_list();
    assert!(others.panel_shows(TITLE_OF_THE_LIST));
    assert!(others.shows(AT_WORK));
}

#[test]
fn the_item_opens_the_list_while_the_window_shows_no_holder() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.world.holder.turns_away_with = Some(Reason::TooManyViewers);
    others.world.end_the_holder();
    others.world.begin_the_holder();
    others.wait_until("a window without a holder", |others| {
        let labels = others.world.last_elements();
        labels.iter().any(|label| label == TOO_MANY_VIEWERS)
    });
    others.open_the_list();
    assert!(others.panel_shows(TITLE_OF_THE_LIST));
}

#[test]
fn the_item_has_no_key() {
    let others = WorldWithOthers::of(&[]);
    let entries = others.world.orders.iter().filter_map(|order| {
        if let Order::ShowMenus(menus) = order {
            Some(menus.iter().flat_map(|menu| &menu.lines))
        } else {
            None
        }
    });
    let keys: Vec<&str> = entries
        .flatten()
        .filter_map(|line| {
            if let MenuLine::Entry(entry) = line
                && entry.title == TITLE_OF_THE_LIST
            {
                Some(entry.key.as_str())
            } else {
                None
            }
        })
        .collect();
    assert_ne!(keys, [""; 0]);
    assert!(keys.iter().all(|key| key.is_empty()));
}
