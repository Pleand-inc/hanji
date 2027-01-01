#![cfg(test)]

use hanji_configuration::pipe::elements::ElementKind;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::picture::Item;
use hanji_configuration::pipe::shape::{Area, Point};
use hanji_configuration::pipe::told::{Key, Modifier};
use hanji_protocol::answer::Refusal;
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::screen::Modes;
use hanji_protocol::tabs::{Tab, TabChange};
use hanji_protocol::terminal::State;

use crate::holder_of_a_test::{HolderOfATest, terminal};
use crate::menus_of_commands::leave_the_menu;
use crate::names::field;
use crate::pressed_keys::{ESCAPE, UP, command, letter, letter_key, named, with};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{LONGEST_WAIT_FOR_THE_ELEMENTS, World, no_modes, tab, tabs, with_a_drawer};

const DOWN: u16 = 0x7D;
const LEFT_BRACKET: u16 = 33;
const RIGHT_BRACKET: u16 = 30;
const DIGITS: [(u16, &str); 9] = [
    (18, "1"),
    (19, "2"),
    (20, "3"),
    (21, "4"),
    (23, "5"),
    (22, "6"),
    (26, "7"),
    (28, "8"),
    (25, "9"),
];
const EVERY_FLAG_OF_THE_KITTY_PROTOCOL: u8 = 31;
const NEW_TAB: &str = "새 탭";
pub const FOLDERS: &str = "다른 폴더에서 새 탭 열기";
const SETTINGS: &str = "설정";
const MILLISECONDS_THAT_THE_NOTICE_OF_A_FONT_COVERS_THE_LOWEST_ROW: u64 = 6_000;
const WINDOW_WITH_THE_TAB_BAR: &str = "
(define-part :window
  (lambda (view)
    (column
      (tab-bar :height 32)
      (agent-terminal :grow 1)
      (drawer :height 200))))";

fn entries(world: &World) -> Vec<(&str, Area)> {
    let elements = world.elements().iter();
    elements
        .filter(|held| matches!(held.kind, ElementKind::EntryOfAList { .. }))
        .map(|held| (held.label.as_str(), held.area))
        .collect()
}

fn rows(world: &World) -> Vec<(&str, Area)> {
    let entries = entries(world).into_iter();
    entries
        .filter(|(label, _)| ![NEW_TAB, FOLDERS, SETTINGS].contains(label))
        .collect()
}

pub fn click_the_button(world: &mut World, label: &str) {
    let mut elements = world.elements().iter();
    let button = elements.find(|held| held.label == label).unwrap();
    let middle = middle_of(button.area);
    world.click(1, (middle, &[]));
}

fn asks_for_a_new_tab_alone(world: &World) -> bool {
    matches!(changes(world)[..], [TabChange::Open(_)])
}

pub fn area_of_the_row(world: &World, label: &str) -> Area {
    let mut rows = rows(world).into_iter();
    rows.find(|(held, _)| *held == label).unwrap().1
}

pub fn middle_of(area: Area) -> Point {
    Point {
        x: area.x + area.width / 2.0,
        y: area.y + area.height / 2.0,
    }
}

pub fn middle_of_the_row(world: &World, label: &str) -> Point {
    middle_of(area_of_the_row(world, label))
}

fn rows_of_the_list(world: &World) -> Vec<&str> {
    rows(world).into_iter().map(|(label, _)| label).collect()
}

fn texts_in_the_row(world: &World, label: &str) -> Vec<String> {
    let row = area_of_the_row(world, label);
    let picture = world.orders.iter().rev().find_map(|order| {
        if let Order::Draw { picture, .. } = order {
            Some(picture)
        } else {
            None
        }
    });
    let items = picture.unwrap().items.iter();
    items
        .filter_map(|item| {
            if let Item::Label { area, text, .. } = item {
                let corner = Point {
                    x: area.x,
                    y: area.y,
                };
                (row.holds(corner) && !text.is_empty()).then(|| text.clone())
            } else {
                None
            }
        })
        .collect()
}

fn with_command_and_shift(key: Key) -> Key {
    with(key, &[Modifier::Command, Modifier::Shift])
}

fn keys_of_the_table() -> Vec<Key> {
    let of_the_places = DIGITS.map(|(code, digit)| {
        let key = letter_key(code, (digit, digit));
        with(key, &[Modifier::Command])
    });
    let with_shift = [
        letter_key(LEFT_BRACKET, ("[", "[")),
        letter_key(RIGHT_BRACKET, ("]", "]")),
        named(UP),
        named(DOWN),
        letter("r"),
        letter("j"),
    ];
    ["t", "o", "j", "w"]
        .map(command)
        .into_iter()
        .chain(of_the_places)
        .chain(with_shift.map(with_command_and_shift))
        .collect()
}

fn asks_for_every_key() -> Modes {
    Modes {
        keyboard_flags: EVERY_FLAG_OF_THE_KITTY_PROTOCOL,
        ..no_modes()
    }
}

fn refuses_what_was_asked(world: &mut World) {
    if !changes(world).is_empty() {
        world.holder.refuse_the_last(Refusal::TooManyTabs);
        world.settle();
    }
}

fn press_and_leave_what_it_began(world: &mut World, key: Key) {
    world.press_and_let_go(key);
    refuses_what_was_asked(world);
    leave_the_menu(world);
    if field(world).is_some() {
        world.press_and_let_go(named(ESCAPE));
    }
}

fn input_of_both(world: &World) -> [Vec<u8>; 2] {
    [10, 11].map(|terminal| world.holder.typed_into(terminal))
}

#[test]
fn the_key_for_the_keyboard_moves_it_and_leaves_the_drawer_open() {
    let mut world = World::as_shipped(HolderOfATest::with(vec![with_a_drawer(tab(1))]));
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    world.forget();
    world.type_text("a");
    assert_eq!(world.typed(11), "a");
    for (terminal, letter_after_the_key) in [(10, "b"), (11, "c")] {
        world.press_and_let_go(with_command_and_shift(letter("j")));
        assert_eq!(changes(&world), NO_CHANGE);
        assert_eq!(world.session.app.scene.terminals.len(), 2);
        world.type_text(letter_after_the_key);
        assert_eq!(world.typed(terminal), letter_after_the_key);
    }
}

#[test]
fn a_tab_that_a_key_moves_goes_on_being_shown() {
    for (key, place_from_1, order) in [(named(UP), 1, [2, 1, 3]), (named(DOWN), 3, [1, 3, 2])] {
        let mut world = World::as_shipped(HolderOfATest::with(tabs(3)));
        world.press_and_let_go(command("2"));
        world.forget();
        world.press_and_let_go(with_command_and_shift(key));
        let tab_number = TabNumber(2);
        let moves = TabChange::Move {
            tab: tab_number,
            place_from_1,
        };
        assert_eq!(changes(&world), [&moves]);
        world.tell_the_tabs(order.map(tab).into());
        world.holder.accept_the_last();
        world.settle();
        assert_eq!(world.session.shown_tab(), Some(tab_number));
        assert_eq!(
            rows_of_the_list(&world),
            order.map(|number| format!("탭 {number}"))
        );
    }
}

#[test]
fn no_key_of_the_table_reaches_a_program_that_asks_for_every_key() {
    let open = with_a_drawer(tab(1));
    let closed = Tab {
        drawer_is_open: false,
        ..open.clone()
    };
    for shown in [closed, open] {
        let mut world = World::as_shipped(HolderOfATest::with(vec![shown]));
        for terminal in [10, 11] {
            world.use_modes(terminal, asks_for_every_key());
        }
        let once_from_each_terminal = [keys_of_the_table(), keys_of_the_table()].concat();
        for key in once_from_each_terminal {
            world.forget_the_messages();
            press_and_leave_what_it_began(&mut world, key.clone());
            assert_eq!(input_of_both(&world), [b"", b""], "{key:?}");
        }
        world.type_text("a");
        assert_ne!(input_of_both(&world), [b"", b""]);
    }
}

#[test]
fn a_row_without_a_report_shows_its_name_alone_whatever_the_agent_asks_on_its_screen() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(1)));
    world.show(10, &["Do you want to proceed?"]);
    assert_eq!(world.rows_shown(0)[0], "Do you want to proceed?");
    assert_eq!(rows_of_the_list(&world), ["탭 1"]);
    assert_eq!(texts_in_the_row(&world, "탭 1"), ["탭 1"]);
}

#[test]
fn a_row_whose_report_was_taken_back_has_no_mark_and_no_name_of_a_status() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(1)));
    world.report(10, World::record());
    assert_eq!(texts_in_the_row(&world, "탭 1, 쉬는 중"), ["○", "탭 1"]);
    world.holder.set_the_terminal(terminal(10, State::Running));
    world.settle();
    assert_eq!(texts_in_the_row(&world, "탭 1"), ["탭 1"]);
}

#[test]
fn a_place_text_that_arrives_stands_in_the_row_and_in_the_label_told_to_the_window_program() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(2)));
    let before = ["탭 1", "탭 2"].map(|label| area_of_the_row(&world, label));

    let first = Tab {
        place: "fix-login".to_owned(),
        ..tab(1)
    };
    world.tell_the_tabs(vec![first, tab(2)]);
    world.wait(LONGEST_WAIT_FOR_THE_ELEMENTS);

    let label = "탭 1, fix-login";
    assert_eq!(texts_in_the_row(&world, label), ["탭 1", "fix-login"]);
    assert!(world.has_told_an_element(label));
    let after = [label, "탭 2"].map(|label| area_of_the_row(&world, label));
    assert_eq!(after, before);
}

#[test]
fn the_texts_of_a_tab_are_shown_as_they_are_written() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(1)));
    world.tell_the_tabs(vec![Tab {
        name: "Fix the login".to_owned(),
        place: "fix-login".to_owned(),
        ..tab(1)
    }]);
    assert_eq!(
        texts_in_the_row(&world, "Fix the login, fix-login"),
        ["Fix the login", "fix-login"]
    );
}

#[test]
fn a_click_on_the_third_row_shows_its_tab_and_gives_it_the_keyboard() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(3)));
    assert_eq!(world.shown_tab(), Some(1));
    let third = middle_of_the_row(&world, "탭 3");
    world.click(1, (third, &[]));
    world.type_text("y");
    assert_eq!(world.shown_tab(), Some(3));
    assert_eq!(world.typed(30), "y");
}

#[test]
fn the_line_at_the_head_of_the_list_opens_a_tab() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(2)));
    let labels = entries(&world).into_iter().map(|(label, _)| label);
    assert_eq!(
        labels.collect::<Vec<_>>(),
        [NEW_TAB, FOLDERS, "탭 1", "탭 2", SETTINGS]
    );
    world.wait(MILLISECONDS_THAT_THE_NOTICE_OF_A_FONT_COVERS_THE_LOWEST_ROW);
    world.forget();
    click_the_button(&mut world, NEW_TAB);
    assert!(asks_for_a_new_tab_alone(&world), "{:?}", changes(&world));
    world.tell_the_tabs(tabs(3));
    assert_eq!(rows_of_the_list(&world), ["탭 1", "탭 2", "탭 3"]);
}

fn areas_of_the_lines(world: &World) -> [Area; 2] {
    let entries = entries(world);
    [NEW_TAB, SETTINGS].map(|line| {
        let mut entries = entries.iter();
        entries.find(|(label, _)| *label == line).unwrap().1
    })
}

#[test]
fn the_rows_of_64_tabs_scroll_to_the_last_between_the_lines_which_stay() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(64)));
    let lines = areas_of_the_lines(&world);
    let over_the_rows = middle_of(rows(&world)[0].1);

    world.turn_the_wheel(-200.0, (over_the_rows, &[]));

    let (label, last) = *rows(&world).last().unwrap();
    assert_eq!(label, "탭 64");
    assert!(last.y + last.height <= lines[1].y, "{last:?} {lines:?}");
    assert_eq!(areas_of_the_lines(&world), lines);
}

#[test]
fn a_tab_bar_of_the_user_without_a_window_of_the_user_is_not_shown() {
    let mut world = World::unattached_as_shipped(HolderOfATest::with(tabs(1)));
    world.write_the_configuration_of_the_user(
        "(bind-key \"cmd+u\" 'new-tab)
         (define-part :tab-bar (lambda (view) (row :label \"내 탭 줄\")))",
    );
    world.begin_the_holder();
    world.start_the_app_again();
    world.wait(MILLISECONDS_THAT_THE_NOTICE_OF_A_FONT_COVERS_THE_LOWEST_ROW);
    assert_eq!(world.notice(), None);
    assert!(
        !world.labels().contains(&"내 탭 줄"),
        "{:?}",
        world.labels()
    );
    world.forget();
    world.press_and_let_go(command("u"));
    assert!(asks_for_a_new_tab_alone(&world), "{:?}", changes(&world));
}

#[test]
fn a_click_in_the_tab_bar_of_a_window_of_the_user_shows_a_tab_and_opens_one() {
    let mut world = World::unattached_as_shipped(HolderOfATest::with(tabs(2)));
    world.write_the_configuration_of_the_user(WINDOW_WITH_THE_TAB_BAR);
    world.begin_the_holder();
    world.start_the_app_again();
    assert_eq!(world.shown_tab(), Some(1));
    world.forget();
    click_the_button(&mut world, "탭 2");
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(changes(&world), NO_CHANGE);
    click_the_button(&mut world, NEW_TAB);
    assert!(asks_for_a_new_tab_alone(&world), "{:?}", changes(&world));
}
