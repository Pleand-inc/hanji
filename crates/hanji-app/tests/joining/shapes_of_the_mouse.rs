#![cfg(test)]

use hanji_configuration::pipe::order::{Order, ShapeOfTheMouse};
use hanji_configuration::pipe::shape::{Area, Point};
use hanji_configuration::pipe::told::{Clipboard, Modifier, MousePhase, Told};
use hanji_protocol::answer::Records;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::screen::{Modes, MouseReports};
use hanji_protocol::terminal::{End, State};

use crate::as_shipped::{middle_of, middle_of_the_row};
use crate::attaching::MILLISECONDS_OF_A_TRY;
use crate::drawn::{PLAIN_WINDOW, described, labels, last_picture};
use crate::finding::searched::{
    HEIGHT_OF_THE_BAR, ROWS_OF_THE_HISTORY, bar, find, with_the_output,
};
use crate::holder_of_a_test::HolderOfATest;
use crate::links::{linked, opened, underlines_a_link};
use crate::names::field;
use crate::pressed_keys::command;
use crate::quick_terminal::opened::{in_the_cell, shown};
use crate::settings::shown::{opened_with, started_as_shipped};
use crate::world::{
    COLUMNS, ROWS, World, cell, no_modes, row_of_the_list, tab, tabs, with_a_drawer,
};

const TAB_BAR_AND_LIST: &str = "
(define-part :window
  (lambda (view)
    (column
      (tab-bar :height 36)
      (row :grow 1
        (agent-list :width 240)
        (agent-terminal :grow 1)))))";
const TEXT_WITH_A_COMMAND: &str = "(column (text :height 20 :on-click '(show 1) \"말\"))";
const BESIDE_THE_ROWS: Point = Point { x: 100.0, y: 500.0 };
const TRY_AGAIN: &str = "다시 시도";
const COMMAND: &[Modifier] = &[Modifier::Command];
const SHIFT: &[Modifier] = &[Modifier::Shift];

pub fn shape(world: &World) -> ShapeOfTheMouse {
    shapes_told(world).pop().unwrap_or_default()
}

pub fn shape_at(world: &mut World, point: Point) -> ShapeOfTheMouse {
    world.move_to((point, &[]));
    shape(world)
}

fn shapes_told(world: &World) -> Vec<ShapeOfTheMouse> {
    let orders = world.orders.iter();
    orders
        .filter_map(|order| {
            if let Order::ShowTheMouseAs(shape) = order {
                Some(*shape)
            } else {
                None
            }
        })
        .collect()
}

pub fn areas_told_as(world: &World, label: &str) -> Vec<Area> {
    let told = world.told_elements().iter();
    told.filter(|element| element.label == label)
        .map(|element| element.area)
        .collect()
}

fn the_one_told_as(world: &World, label: &str) -> Point {
    let [area] = areas_told_as(world, label).try_into().unwrap();
    middle_of(area)
}

pub fn is_asked_about_a_paste(world: &mut World) {
    world.press_and_let_go(command("v"));
    world.give_the_clipboard(Clipboard::Text("하나\n둘".to_owned()));
}

pub fn tells_a_notice(world: &mut World) -> Point {
    world.holder.tell(&FromHolder::Records(Records::NotSaved));
    world.settle();
    middle_of(world.area_of_the_notice().unwrap())
}

pub fn without_a_holder() -> World {
    let mut world = World::unattached(HolderOfATest::with(tabs(1)), "");
    world.show_the_window();
    world.wait(MILLISECONDS_OF_A_TRY);
    world.wait(1_000);
    world
}

pub fn during_a_try() -> World {
    let mut world = World::unattached(HolderOfATest::with(tabs(1)), "");
    world.put_the_program("hanji-holder");
    world.holder.answers_a_first_message = false;
    world.begin_the_holder();
    world.show_the_window();
    world
}

#[test]
fn what_the_configuration_draws_with_a_command_has_the_hand() {
    let mut world = opened_with(tabs(2), &[("init.scm", TAB_BAR_AND_LIST)]);
    world.wait(1_000);
    let ground = Point { x: 100.0, y: 700.0 };
    for (label, count) in [
        ("탭 2", 2),
        ("새 탭", 2),
        ("닫기", 1),
        ("커서 모양, 네모, 고름", 1),
        ("커서 모양, 막대", 1),
    ] {
        let areas = areas_told_as(&world, label);
        assert_eq!(areas.len(), count, "{label}");
        for area in areas {
            assert_eq!(shape_at(&mut world, ground), ShapeOfTheMouse::Arrow);
            let over_it = shape_at(&mut world, middle_of(area));
            assert_eq!(over_it, ShapeOfTheMouse::Hand, "{label}");
        }
    }
}

#[test]
fn a_button_of_a_question_of_an_empty_window_and_of_one_without_a_holder_has_the_hand() {
    let mut asking = World::of(tabs(1));
    is_asked_about_a_paste(&mut asking);
    let mut empty = World::of(Vec::new());
    empty.tell_the_tabs(Vec::new());
    let cases = vec![
        (asking, "취소"),
        (empty, "새 탭"),
        (without_a_holder(), TRY_AGAIN),
    ];
    for (mut world, label) in cases {
        world.wait(1_000);
        let button = the_one_told_as(&world, label);
        assert_eq!(shape_at(&mut world, button), ShapeOfTheMouse::Hand);
    }
}

#[test]
fn a_text_that_a_person_gave_a_command_has_the_hand() {
    let parts = [PLAIN_WINDOW, "(row)", TEXT_WITH_A_COMMAND];
    let mut world = described((tabs(1), ""), parts);
    let hand = shape_at(&mut world, row_of_the_list(0));
    assert_eq!(hand, ShapeOfTheMouse::Hand);
    let below = shape_at(&mut world, row_of_the_list(1));
    assert_eq!(below, ShapeOfTheMouse::Arrow);
}

#[test]
fn a_notice_has_the_hand_over_a_terminal_and_over_the_settings() {
    let cases = vec![
        (World::of(tabs(1)), ShapeOfTheMouse::Text),
        (opened_with(tabs(1), &[]), ShapeOfTheMouse::Arrow),
    ];
    for (mut world, below) in cases {
        let place = world.session.app.place_of_the_terminals.unwrap();
        let on_the_notice = tells_a_notice(&mut world);
        assert!(place.holds(on_the_notice));
        let over_it = shape_at(&mut world, on_the_notice);
        assert_eq!(over_it, ShapeOfTheMouse::Hand);
        world.click(1, (on_the_notice, &[]));
        assert_eq!(world.notice(), None);
        assert_eq!(shape(&world), below);
    }
}

#[test]
fn a_link_has_the_hand_while_command_is_held() {
    let mut world = World::of(tabs(1));
    let row = linked("https://example.com", "https://example.org/a");
    world.show_rows(10, vec![row]);
    let shapes = [&[], COMMAND, &[]].map(|held| {
        world.move_to((cell(3, 0), &[]));
        world.hold(held);
        shape(&world)
    });
    let [hand, text] = [ShapeOfTheMouse::Hand, ShapeOfTheMouse::Text];
    assert_eq!(shapes, [text, hand, text]);
}

#[test]
fn the_field_of_the_find_bar_and_that_of_a_name_have_the_text_shape() {
    let mut searched = with_the_output(&[(1_020, "error")], ROWS_OF_THE_HISTORY);
    find(&mut searched, "error");
    let mut renamed = World::of(tabs(1));
    renamed.press_and_let_go(command("r"));
    let worlds = vec![searched, renamed];
    for mut world in worlds {
        let beside = shape_at(&mut world, BESIDE_THE_ROWS);
        assert_eq!(beside, ShapeOfTheMouse::Arrow);
        let in_the_field = middle_of(field(&world).unwrap().area);
        assert_eq!(shape_at(&mut world, in_the_field), ShapeOfTheMouse::Text);
    }
}

#[test]
fn a_terminal_has_the_text_shape_over_a_text_and_over_an_empty_cell() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.show(10, &["word"]);
    world.show(11, &["word"]);
    let in_the_drawer = [(1, 0), (20, 5)].map(|(column, row)| world.in_the_drawer(column, row));
    for point in [[cell(1, 0), cell(20, 5)], in_the_drawer].concat() {
        assert_eq!(
            shape_at(&mut world, row_of_the_list(0)),
            ShapeOfTheMouse::Hand
        );
        assert_eq!(shape_at(&mut world, point), ShapeOfTheMouse::Text);
    }
    for point in [in_the_cell(0, 0), in_the_cell(20, 5)] {
        assert_eq!(shape_at(&mut shown(), point), ShapeOfTheMouse::Text);
    }
}

#[test]
fn a_program_with_the_mouse_has_the_arrow_until_shift_or_the_history_takes_it_back() {
    let mut world = World::of(tabs(1));
    world.write_numbered_rows(10, 100);
    let asked = Modes {
        mouse: MouseReports::Presses,
        ..no_modes()
    };
    world.use_modes(10, asked);
    let [arrow, text] = [ShapeOfTheMouse::Arrow, ShapeOfTheMouse::Text];
    assert_eq!(
        shape_at(&mut world, row_of_the_list(0)),
        ShapeOfTheMouse::Hand
    );
    assert_eq!(shape_at(&mut world, cell(3, 3)), arrow);
    let shapes = [SHIFT, &[]].map(|held| {
        world.hold(held);
        shape(&world)
    });
    assert_eq!(shapes, [text, arrow]);
    world.turn_the_wheel(5.0, (cell(3, 3), SHIFT));
    world.hold(&[]);
    assert_eq!(world.rows_shown(0)[0], "row 95");
    assert_eq!(shape(&world), text);
}

#[test]
fn what_takes_no_press_has_the_arrow() {
    let mut settings = opened_with(tabs(1), &[]);
    let drawn = labels(last_picture(&settings)).into_iter();
    let mut names = drawn.filter(|(_, text)| *text == "커서 모양");
    let name = middle_of(names.next().unwrap().0);
    let mut searched = with_the_output(&[(1_020, "error")], ROWS_OF_THE_HISTORY);
    find(&mut searched, "error");
    let bar = bar(&searched).unwrap();
    let count = Point {
        x: bar.x + bar.width - 20.0,
        y: bar.y + HEIGHT_OF_THE_BAR / 2.0,
    };
    let mut trying = during_a_try();
    let button = the_one_told_as(&trying, TRY_AGAIN);
    for (world, point) in [
        (&mut World::of(tabs(2)), row_of_the_list(2)),
        (&mut settings, name),
        (&mut searched, count),
        (&mut trying, button),
    ] {
        world.move_to((cell(3, 10), &[]));
        assert_eq!(shape_at(world, point), ShapeOfTheMouse::Arrow, "{point:?}");
    }
}

#[test]
fn a_question_leaves_the_arrow_to_what_lies_beside_its_box() {
    let mut world = World::of(tabs(2));
    let [row, terminal] = [row_of_the_list(1), cell(3, 1)];
    assert_eq!(shape_at(&mut world, row), ShapeOfTheMouse::Hand);
    is_asked_about_a_paste(&mut world);
    for point in [row, terminal] {
        assert_eq!(shape_at(&mut world, point), ShapeOfTheMouse::Arrow);
    }
}

fn middle_of_the_text_after_the_end_of_the_agent(world: &mut World) -> Point {
    let ended = State::Ended(End::Status(0));
    world.holder.set_the_state_of(10, ended);
    world.settle();
    let drawn = labels(last_picture(world)).into_iter();
    let mut sentences = drawn.filter(|(_, text)| text.starts_with("에이전트가 끝났어요"));
    middle_of(sentences.next().unwrap().0)
}

#[test]
fn a_press_on_a_text_over_a_terminal_gives_that_terminal_the_keys() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    let sentence = middle_of_the_text_after_the_end_of_the_agent(&mut world);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    let have_the_keys = |world: &World| {
        let terminals = world.session.app.scene.terminals.iter();
        terminals.map(|shown| shown.is_focused).collect::<Vec<_>>()
    };
    assert_eq!(have_the_keys(&world), [false, true]);
    world.click(1, (sentence, &[]));
    assert_eq!(have_the_keys(&world), [true, false]);
}

#[test]
fn a_press_on_a_text_over_a_terminal_keeps_what_is_selected_above_it() {
    let mut world = World::of(tabs(1));
    world.show(10, &["selected"]);
    let sentence = middle_of_the_text_after_the_end_of_the_agent(&mut world);
    world.press_at(1, (cell(0, 0), &[]));
    world.drag_to((cell(4, 0), &[]));
    world.let_go_at(1, (cell(4, 0), &[]));
    let selected = world.session.app.scene.terminals[0].selection;
    assert!(selected.is_some());
    world.click(1, (sentence, &[]));
    assert_eq!(world.session.app.scene.terminals[0].selection, selected);
}

#[test]
fn a_text_over_a_terminal_has_the_arrow_and_a_press_on_it_reaches_nothing_that_it_covers() {
    let mut world = World::of(tabs(1));
    let row = linked(&"a".repeat(usize::from(COLUMNS)), "https://example.org/a");
    world.show_rows(10, vec![row; usize::from(ROWS)]);
    let sentence = middle_of_the_text_after_the_end_of_the_agent(&mut world);
    let above = cell(3, 0);
    assert_eq!(shape_at(&mut world, above), ShapeOfTheMouse::Text);
    assert_eq!(shape_at(&mut world, sentence), ShapeOfTheMouse::Arrow);

    world.press_at(1, (sentence, &[]));
    world.drag_to((above, &[]));
    assert_eq!(world.session.app.scene.terminals[0].selection, None);
    world.let_go_at(1, (above, &[]));
    world.move_to((sentence, COMMAND));
    assert_eq!(shape(&world), ShapeOfTheMouse::Arrow);
    assert!(!underlines_a_link(&world));
    world.click(1, (sentence, COMMAND));
    assert_eq!(opened(&world), [""; 0]);
    world.click(1, (above, COMMAND));
    assert_eq!(opened(&world), ["https://example.org/a"]);
}

#[test]
fn the_shape_follows_what_comes_under_a_pointer_that_stands_still() {
    let mut world = opened_with(tabs(1), &[]);
    world.wait(1_000);
    let close = the_one_told_as(&world, "닫기");
    assert_eq!(shape_at(&mut world, close), ShapeOfTheMouse::Hand);
    world.click(1, (close, &[]));
    assert_eq!(shape(&world), ShapeOfTheMouse::Text);
}

#[test]
fn a_window_that_is_not_active_has_the_arrow_until_a_click_makes_it_active() {
    let mut world = World::of(tabs(2));
    let row = row_of_the_list(1);
    assert_eq!(shape_at(&mut world, row), ShapeOfTheMouse::Hand);
    world.change_the_window(|window| window.is_active = false);
    assert_eq!(shape(&world), ShapeOfTheMouse::Arrow);
    let press = world.mouse((MousePhase::PressThatActivates, 1), row);
    world.tell(Told::Mouse(press));
    world.change_the_window(|window| window.is_active = true);
    world.let_go_at(1, (row, &[]));
    assert_eq!(shape(&world), ShapeOfTheMouse::Hand);
}

#[test]
fn a_shape_is_told_once_and_the_arrow_not_before_another_one() {
    let mut world = World::of(tabs(1));
    world.move_to((row_of_the_list(5), &[]));
    for column in 0..5 {
        world.move_to((cell(column, 0), &[]));
    }
    world.move_to((row_of_the_list(5), &[]));
    let [arrow, text] = [ShapeOfTheMouse::Arrow, ShapeOfTheMouse::Text];
    assert_eq!(shapes_told(&world), [text, arrow]);
}

#[test]
fn a_selection_keeps_the_text_shape_until_the_release_over_a_row() {
    let mut world = World::of(tabs(2));
    world.show(10, &["word"]);
    let row = row_of_the_list(1);
    world.press_at(1, (cell(3, 0), &[]));
    assert_eq!(shape(&world), ShapeOfTheMouse::Text);
    world.drag_to((row, &[]));
    assert_eq!(shape(&world), ShapeOfTheMouse::Text);
    world.let_go_at(1, (row, &[]));
    assert_eq!(shape(&world), ShapeOfTheMouse::Hand);
}

#[test]
fn a_dragged_tab_keeps_the_hand_until_the_release_over_a_terminal() {
    let mut world = started_as_shipped(tabs(3), &[]);
    let row = middle_of_the_row(&world, "탭 3");
    let in_the_terminal = middle_of(world.area_of_the_terminal(0));
    world.press_at(1, (row, &[]));
    assert_eq!(shape(&world), ShapeOfTheMouse::Hand);
    world.drag_to((in_the_terminal, &[]));
    assert_eq!(shape(&world), ShapeOfTheMouse::Hand);
    world.let_go_at(1, (in_the_terminal, &[]));
    assert_eq!(shape(&world), ShapeOfTheMouse::Text);
}
