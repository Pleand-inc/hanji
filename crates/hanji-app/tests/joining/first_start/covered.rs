#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::order::{Act, MenuLine, Order};
use hanji_configuration::pipe::shape::{Area, Point, Size};
use hanji_configuration::pipe::told::{Modifier, Told};
use hanji_protocol::answer::Records;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::viewer::FromViewer;

use super::shown::{CHOSEN_HOME, OTHER, SENTENCE, TAKE, TITLE, stands, started_with, that_asks};
use crate::as_shipped::{click_the_button, middle_of};
use crate::menus::lines_of_the_menu;
use crate::menus_of_commands::last_menu;
use crate::names::field;
use crate::pressed_keys::{ENTER, ESCAPE, command, control, letter, letter_key, named, with};
use crate::settings::shown::{are_open, press_the_key_of_the_settings};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{CHOSEN_FOLDER, LONGEST_WAIT_FOR_THE_ELEMENTS, World, tabs};

const KEYS_OF_THE_QUICK_TERMINAL: &str = "
(bind-key \"global:ctrl+opt+t\" 'toggle-quick-terminal)
(bind-key \"cmd+k\" 'toggle-quick-terminal)";

const WINDOW_WITH_THE_LIST_AND_THE_TAB_BAR: &str = "
(define-part :window
  (lambda (view)
    (row
      (agent-list :width 240)
      (column
        :grow 1
        (tab-bar :height 32)
        (agent-terminal :grow 1)
        (drawer :height 200)))))";
const HEIGHT_WITH_ROOM_FOR_THE_SETTINGS: f32 = 1_000.0;

fn size(width: f32, height: f32) -> Size {
    Size { width, height }
}

fn with_a_notice_in(size: Size) -> World {
    let mut world = that_asks(1);
    world.change_the_window(|window| window.size = size);
    world.holder.tell(&FromHolder::Records(Records::NotSaved));
    world.settle();
    world
}

fn has_told_the_programs_nothing(world: &World) -> bool {
    let mut heard = world.holder.heard.iter();
    !heard.any(|message| matches!(message, FromViewer::Input(_)))
}

fn count_of_the_toggles(world: &World) -> usize {
    let toggle = Order::Act(Act::ShowOrHideTheQuickTerminal);
    let orders = world.orders.iter();
    orders.filter(|order| **order == toggle).count()
}

fn is_every_item_for_tabs_off(world: &World) -> bool {
    let lines = lines_of_the_menu(world, "탭").into_iter();
    lines
        .filter_map(|line| {
            if let MenuLine::Entry(entry) = line {
                Some(entry.is_enabled)
            } else {
                None
            }
        })
        .all(|is_enabled| !is_enabled)
}

fn areas_of(world: &World, label: &str) -> Vec<Area> {
    let elements = world.elements().iter();
    elements
        .filter(|element| element.label == label)
        .map(|element| element.area)
        .collect()
}

#[test]
fn a_notice_stands_under_what_the_question_holds() {
    let world = with_a_notice_in(size(960.0, 800.0));
    let notice = world.area_of_the_notice().unwrap();
    assert!((800.0 - notice.y - notice.height - 8.0).abs() < 0.01);
    for element in world.elements() {
        let end = element.area.y + element.area.height;
        assert!(end <= notice.y, "{element:?}");
    }
}

#[test]
fn a_notice_over_the_button_of_a_low_window_goes_with_a_click_and_the_next_one_presses() {
    let mut world = with_a_notice_in(size(480.0, 320.0));
    let here = Point { x: 240.0, y: 100.0 };
    world.turn_the_wheel(-100.0, (here, &[]));
    let notice = world.area_of_the_notice().unwrap();
    assert!(notice.meets(areas_of(&world, TAKE)[0]));
    world.click_the_notice();
    assert_eq!(world.notice(), None);
    assert!(world.labels().contains(&TAKE));
    click_the_button(&mut world, TAKE);
    assert!(!world.labels().contains(&TAKE));
}

#[test]
fn a_key_under_the_question_reaches_nothing_but_the_menu() {
    let mut world = that_asks(1);
    world.change_the_window(|window| window.size.height = HEIGHT_WITH_ROOM_FOR_THE_SETTINGS);
    world.forget();
    for key in [
        letter("a"),
        control("c"),
        named(ESCAPE),
        letter_key(5, ("ㅎ", "g")),
        command("t"),
        command("o"),
    ] {
        world.press_and_let_go(key.clone());
        assert!(stands(&world), "{key:?}");
        assert!(has_told_the_programs_nothing(&world), "{key:?}");
        assert_eq!(changes(&world), NO_CHANGE, "{key:?}");
        assert_eq!(last_menu(&world), None, "{key:?}");
    }
    press_the_key_of_the_settings(&mut world);
    assert!(are_open(&world));
}

#[test]
fn a_key_that_holds_in_every_app_shows_the_quick_terminal_over_the_question() {
    let files = [("init.scm", KEYS_OF_THE_QUICK_TERMINAL)];
    let mut world = started_with(tabs(1), &files);
    assert!(stands(&world));
    let in_every_app = with(letter("t"), &[Modifier::Control, Modifier::Option]);
    world.press_and_let_go(command("k"));
    assert_eq!(count_of_the_toggles(&world), 0);
    world.press_and_let_go(in_every_app);
    assert_eq!(count_of_the_toggles(&world), 1);
    assert!(stands(&world));
}

#[test]
fn copying_pasting_and_finding_reach_no_terminal_under_the_question() {
    let mut world = that_asks(1);
    world.forget();
    for key in ["v", "c", "f"] {
        world.press_and_let_go(command(key));
    }
    for item in [MenuItem::Paste, MenuItem::Copy, MenuItem::Find] {
        world.tell(Told::Chosen(item.number()));
    }
    let asks_for_the_clipboard = |order: &Order| matches!(order, Order::ReadTheClipboard { .. });
    assert!(!world.orders.iter().any(asks_for_the_clipboard));
    assert_eq!(world.copied(), [""; 0]);
    assert!(field(&world).is_none());
    assert!(has_told_the_programs_nothing(&world));
    assert!(stands(&world));
    world.press_and_let_go(named(ENTER));
    assert!(!stands(&world));
}

#[test]
fn every_item_for_tabs_is_off_also_once_the_window_is_closed() {
    let mut world = that_asks(1);
    assert!(is_every_item_for_tabs_off(&world));
    world.change_the_window(|window| {
        window.is_visible = false;
        window.is_active = false;
    });
    world.tell(Told::TheWindowWasClosed);
    assert!(is_every_item_for_tabs_off(&world));
}

#[test]
fn a_click_and_the_wheel_reach_nothing_of_what_the_question_covers() {
    let of_the_person = ("init.scm", WINDOW_WITH_THE_LIST_AND_THE_TAB_BAR);
    let uncovered = started_with(tabs(2), &[of_the_person, ("settings.scm", CHOSEN_FOLDER)]);
    let of_the_second_tab = areas_of(&uncovered, "탭 2");
    assert_eq!(of_the_second_tab.len(), 2);
    let in_the_terminal = middle_of(uncovered.area_of_the_terminal(0));

    let mut world = started_with(tabs(2), &[of_the_person]);
    assert!(stands(&world));
    world.forget();
    for area in of_the_second_tab {
        world.click(1, (middle_of(area), &[]));
    }
    world.turn_the_wheel(3.0, (in_the_terminal, &[]));
    assert!(stands(&world));
    assert_eq!(world.shown_tab(), Some(1));
    assert!(has_told_the_programs_nothing(&world));
}

#[test]
fn what_is_read_aloud_is_the_question_alone() {
    let mut world = that_asks(2);
    world.wait(LONGEST_WAIT_FOR_THE_ELEMENTS);
    let [first, second] = TITLE;
    let told: Vec<&str> = world
        .told_elements()
        .iter()
        .map(|element| element.label.as_str())
        .collect();
    assert_eq!(told, [first, second, SENTENCE, CHOSEN_HOME, OTHER, TAKE]);
}
