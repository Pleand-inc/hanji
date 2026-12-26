#![cfg(test)]

use hanji_configuration::pipe::picture::Item;
use hanji_configuration::pipe::shape::{Area, Color, Point};
use hanji_configuration::pipe::told::{Appearance, Clipboard, Modifier};
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::screen::{Mode, Modes, MouseReports};
use hanji_protocol::tabs::TabChange;

use crate::drawn::{PLAIN_WINDOW, area, described, fills_of, last_picture, opaque};
use crate::lists::entries;
use crate::pressed_keys::{ESCAPE, command, named};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, cell, modes, tab, tabs};

const COLORS: &str = r##"
(set-options!
  :light-colors (table :background "#ffffff" :foreground "#1f2328")
  :dark-colors (table :background "#101010" :foreground "#e6e6e6"))"##;
const APART: &str = r##"
(scroll :padding 10 :gap 10
  (map (lambda (tab)
         (row :height 20 :hover-background "#334455"
              :on-click (list 'show (get tab :id)) :moves-tab (get tab :id)
           (text (get tab :name))))
       (get view :tabs)))"##;
const WITHOUT_ROOM: &str = "
(scroll
  (map (lambda (tab)
         (row :height 20 :on-click (list 'show (get tab :id)) :moves-tab (get tab :id)
           (text (get tab :name))))
       (get view :tabs)))";
const SIDE_BY_SIDE: &str = "
(row :padding 10 :gap 10
  (map (lambda (tab)
         (row :width 30 :height 20 :on-click (list 'show (get tab :id)) :moves-tab (get tab :id)))
       (get view :tabs)))";
const IN_TWO_COLUMNS: &str = "
(let ((node-of (lambda (tab)
                 (row :height 20 :on-click (list 'show (get tab :id)) :moves-tab (get tab :id))))
      (is-first? (lambda (tab) (< (get tab :id) 3))))
  (row
    (column :width 100 (map node-of (filter is-first? (get view :tabs))))
    (column :width 100
      (text :height 20 \"다른 탭\")
      (map node-of (filter (lambda (tab) (not (is-first? tab))) (get view :tabs))))))";
const HOVER: Color = opaque(0x33, 0x44, 0x55);
const THICKNESS_OF_THE_LINE: f32 = 2.0;
const HEIGHT_FOR_20_ROWS: f32 = 430.0;
const FAR_BELOW_THE_ROWS: f32 = 400.0;
const IN_THE_PADDING_ABOVE: f32 = 35.0;
const A: f32 = 50.0;
const B: f32 = 80.0;
const C: f32 = 110.0;
const D: f32 = 140.0;

fn above(middle: f32) -> f32 {
    middle - 5.0
}

fn below(middle: f32) -> f32 {
    middle + 5.0
}

fn under_the_gap_after(middle: f32) -> f32 {
    middle + 15.0
}

fn at(y: f32) -> Point {
    Point { x: 50.0, y }
}

fn listed((count, list): (u64, &str)) -> World {
    let mut world = described((tabs(count), COLORS), [PLAIN_WINDOW, "(row)", list]);
    world.forget_the_messages();
    world
}

fn four_apart() -> World {
    listed((4, APART))
}

fn drag(world: &mut World, from: Point, to: Point) {
    world.press_at(1, (from, &[]));
    world.drag_to((to, &[]));
}

fn dragged(from: f32, to: f32) -> World {
    let mut world = four_apart();
    drag(&mut world, at(from), at(to));
    world
}

fn let_go(world: &mut World, point: Point) {
    world.let_go_at(1, (point, &[]));
}

fn lines(world: &World) -> Vec<(Area, Color)> {
    let items = last_picture(world).items.iter();
    items
        .filter_map(|item| {
            if let Item::Fill { area, color, .. } = item {
                let is_thin = area.width.min(area.height) <= THICKNESS_OF_THE_LINE;
                is_thin.then_some((*area, *color))
            } else {
                None
            }
        })
        .collect()
}

fn areas_of_the_lines(world: &World) -> Vec<Area> {
    lines(world).into_iter().map(|(area, _)| area).collect()
}

fn line_at(y: f32) -> Area {
    area((10.0, y - 1.0), (180.0, THICKNESS_OF_THE_LINE))
}

fn moves(tab: u64, place_from_1: u32) -> TabChange {
    TabChange::Move {
        tab: TabNumber(tab),
        place_from_1,
    }
}

fn nothing_happened(world: &World) {
    assert_eq!(changes(world), NO_CHANGE);
    assert_eq!(world.shown_tab(), Some(1));
    assert_eq!(world.notice(), None);
}

#[test]
fn a_row_moves_to_the_place_that_is_marked_and_no_tab_is_switched() {
    for (to, marked, place) in [
        (above(B), 65.0, 2),
        (under_the_gap_after(A), 65.0, 2),
        (IN_THE_PADDING_ABOVE, 35.0, 1),
    ] {
        let mut world = dragged(D, to);
        assert_eq!(areas_of_the_lines(&world), [line_at(marked)], "{to}");

        let_go(&mut world, at(to));

        assert_eq!(changes(&world), [&moves(4, place)], "{to}");
        assert_eq!(world.shown_tab(), Some(1));
        assert_eq!(areas_of_the_lines(&world), []);
    }
}

#[test]
fn the_line_stands_after_the_last_row_and_before_the_first() {
    for (from, to, marked) in [
        (A, below(D), 155.0),
        (A, FAR_BELOW_THE_ROWS, 155.0),
        (D, above(A), 35.0),
    ] {
        let world = dragged(from, to);
        assert_eq!(areas_of_the_lines(&world), [line_at(marked)], "{to}");
    }
}

#[test]
fn a_node_moves_among_those_in_its_own_column_alone() {
    let mut world = listed((4, IN_TWO_COLUMNS));
    let in_the_second = |y| Point { x: 150.0, y };
    let fourth = in_the_second(80.0);
    let over_the_first = at(35.0);
    drag(&mut world, fourth, over_the_first);
    assert_eq!(lines(&world), []);
    let_go(&mut world, over_the_first);
    nothing_happened(&world);

    let over_the_third = in_the_second(55.0);
    drag(&mut world, fourth, over_the_third);
    let_go(&mut world, over_the_third);
    assert_eq!(changes(&world), [&moves(4, 3)]);
}

#[test]
fn a_pointer_that_stays_in_the_row_clicks_it() {
    let mut world = dragged(above(C), below(C));
    assert_eq!(lines(&world), []);
    let_go(&mut world, at(below(C)));
    assert_eq!(changes(&world), NO_CHANGE);
    assert_eq!(world.shown_tab(), Some(3));
}

#[test]
fn the_left_button_with_control_drags_nothing() {
    const CONTROL: &[Modifier] = &[Modifier::Control];
    let mut world = four_apart();
    world.press_at(1, (at(D), CONTROL));
    world.drag_to((at(above(B)), CONTROL));
    assert_eq!(lines(&world), []);
    world.let_go_at(1, (at(above(B)), CONTROL));
    nothing_happened(&world);
}

#[test]
fn a_release_over_a_terminal_moves_nothing_and_tells_its_program_nothing() {
    let mut world = four_apart();
    world.use_modes(
        10,
        Modes {
            mouse: MouseReports::AllMotion,
            ..modes(&[Mode::MouseInTheSgrForm])
        },
    );
    world.forget();
    drag(&mut world, at(D), cell(3, 3));
    assert_eq!(lines(&world), []);
    let_go(&mut world, cell(3, 3));
    nothing_happened(&world);
    assert_eq!(world.typed(10), "");
}

#[test]
fn no_line_stands_where_a_release_moves_nothing() {
    let mut world = four_apart();
    world.press_at(1, (at(B), &[]));
    for to in [
        at(below(A)),
        at(above(C)),
        at(B),
        at(under_the_gap_after(A)),
        at(under_the_gap_after(B)),
        cell(3, 3),
    ] {
        world.drag_to((to, &[]));
        assert_eq!(lines(&world), [], "{to:?}");
    }
}

#[test]
fn a_row_that_comes_back_moves_nothing_and_is_not_clicked() {
    let mut world = dragged(B, below(C));
    assert_eq!(lines(&world).len(), 1);
    world.drag_to((at(above(B)), &[]));
    let_go(&mut world, at(above(B)));
    nothing_happened(&world);
}

#[test]
fn a_question_ends_the_drag_and_takes_escape() {
    let mut world = four_apart();
    world.press_and_let_go(command("v"));
    drag(&mut world, at(D), at(above(B)));
    assert_eq!(lines(&world).len(), 1);

    world.give_the_clipboard(Clipboard::Text("하나\n둘\n셋".to_owned()));

    assert_eq!(lines(&world), []);
    assert!(world.labels().contains(&"붙여넣기"));
    world.press_and_let_go(named(ESCAPE));
    assert!(!world.labels().contains(&"붙여넣기"));
    let_go(&mut world, at(above(B)));
    nothing_happened(&world);
    assert_eq!(world.typed(10), "");
}

#[test]
fn escape_alone_of_the_keys_ends_the_drag_and_reaches_no_program() {
    let mut world = dragged(D, above(B));
    world.type_text("a");
    assert_eq!(world.typed(10), "a");
    assert_eq!(lines(&world).len(), 1);

    world.press_and_let_go(named(ESCAPE));

    assert_eq!(world.typed(10), "");
    assert_eq!(lines(&world), []);
    let_go(&mut world, at(above(B)));
    nothing_happened(&world);
}

#[test]
fn a_tab_that_another_viewer_closes_leaves_the_marked_neighbour() {
    let mut world = dragged(D, above(B));
    world.tell_the_tabs(vec![tab(2), tab(3), tab(4)]);
    let where_the_second_is_now = at(above(A));
    let_go(&mut world, where_the_second_is_now);
    assert_eq!(changes(&world), [&moves(4, 1)]);
}

#[test]
fn a_dragged_tab_that_another_viewer_closes_takes_the_line_with_it() {
    let mut world = dragged(D, above(B));
    assert_eq!(lines(&world).len(), 1);
    world.tell_the_tabs(tabs(3));
    assert_eq!(lines(&world), []);
    world.drag_to((at(above(C)), &[]));
    assert_eq!(lines(&world), []);
    let_go(&mut world, at(above(C)));
    nothing_happened(&world);
}

#[test]
fn the_dragged_row_alone_looks_pointed_at_and_no_row_leaves_its_place() {
    let mut world = four_apart();
    let places =
        |world: &World| -> Vec<Area> { world.elements().iter().map(|held| held.area).collect() };
    let background_at = |world: &World, middle: f32| {
        let row = area((10.0, middle - 10.0), (180.0, 20.0));
        fills_of(last_picture(world), row)
    };
    let before = places(&world);

    drag(&mut world, at(D), at(above(B)));

    assert_eq!(background_at(&world, D), [HOVER]);
    assert_eq!(background_at(&world, B), []);
    assert_eq!(places(&world), before);
}

#[test]
fn the_line_has_the_colour_of_the_text_of_each_appearance() {
    for (appearance, color) in [
        (Appearance::Light, opaque(0x1f, 0x23, 0x28)),
        (Appearance::Dark, opaque(0xe6, 0xe6, 0xe6)),
    ] {
        let mut world = four_apart();
        world.change_the_window(|window| window.appearance = appearance);
        drag(&mut world, at(D), at(above(B)));
        assert_eq!(lines(&world), [(line_at(65.0), color)]);
    }
}

#[test]
fn an_upright_line_stands_between_nodes_side_by_side() {
    const MIDDLE_OF_THE_FIRST: f32 = 25.0;
    const MIDDLE_OF_THE_FOURTH: f32 = 145.0;
    let mut world = listed((4, SIDE_BY_SIDE));
    let at_the = |x| Point { x, y: 50.0 };
    for (from, to, marked) in [
        (MIDDLE_OF_THE_FOURTH, 55.0, 45.0),
        (MIDDLE_OF_THE_FIRST, 115.0, 125.0),
        (MIDDLE_OF_THE_FOURTH, 5.0, 5.0),
        (MIDDLE_OF_THE_FIRST, 180.0, 165.0),
    ] {
        drag(&mut world, at_the(from), at_the(to));
        let upright = area((marked - 1.0, 40.0), (THICKNESS_OF_THE_LINE, 20.0));
        assert_eq!(areas_of_the_lines(&world), [upright], "{to}");
        world.press_and_let_go(named(ESCAPE));
        let_go(&mut world, at_the(to));
    }
    nothing_happened(&world);
}

fn with_20_of_40_rows_in_view() -> World {
    let mut world = listed((40, WITHOUT_ROOM));
    world.change_the_window(|window| window.size.height = HEIGHT_FOR_20_ROWS);
    world
}

fn first_row_in_view(world: &World) -> &str {
    entries(world)[0].0
}

#[test]
fn a_list_moves_four_rows_a_second_under_a_tab_that_is_held_at_its_edge() {
    let mut world = with_20_of_40_rows_in_view();
    assert_eq!(first_row_in_view(&world), "탭 1");
    let at_the_lower_edge = at(415.0);
    drag(&mut world, at(40.0), at_the_lower_edge);
    world.wait_as_the_app_does(2_000);
    assert_eq!(first_row_in_view(&world), "탭 9");
    let above_the_last_row = area((0.0, 409.0), (200.0, THICKNESS_OF_THE_LINE));
    assert_eq!(areas_of_the_lines(&world), [above_the_last_row]);

    world.drag_to((at(35.0), &[]));
    world.wait_as_the_app_does(1_000);
    assert_eq!(first_row_in_view(&world), "탭 5");
}

#[test]
fn a_list_at_its_end_does_not_move_under_a_held_tab() {
    let mut world = with_20_of_40_rows_in_view();
    drag(&mut world, at(80.0), at(35.0));
    world.wait_as_the_app_does(2_000);
    assert_eq!(first_row_in_view(&world), "탭 1");
    let_go(&mut world, cell(3, 3));

    world.turn_the_wheel(-100.0, (at(80.0), &[]));
    assert_eq!(first_row_in_view(&world), "탭 21");
    drag(&mut world, at(380.0), at(425.0));
    world.wait_as_the_app_does(2_000);
    assert_eq!(first_row_in_view(&world), "탭 21");
}
