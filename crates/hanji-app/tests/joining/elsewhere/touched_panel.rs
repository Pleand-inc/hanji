#![cfg(test)]

use hanji_configuration::pipe::order::ShapeOfTheMouse;
use hanji_configuration::pipe::shape::{Area, Color, Point};

use super::look_of_the_panel::{
    WINDOW, after, color_inside, digits_of_this_computer, elements_of_the_panel, grey, opened,
    place, row_in_the_settings, whole_panel, with_the_terminal_colors, words_of,
};
use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::as_shipped::{middle_of, middle_of_the_row};
use crate::drawn::{fills_of, last_picture};
use crate::shapes_of_the_mouse::{areas_told_as, shape, shape_at};

const THIS_COMPUTER: &str = "이 컴퓨터";
const OWN_DEVICES: &str = "내 기기";
const MANAGE: &str = "관리";
const FOUND_AN_ORGANIZATION: &str = "조직 만들기";
const A_SENTENCE: &str = "다른 기기에서 열기가 꺼져 있어요";
const BLACK_ON_WHITE: (&str, &str) = ("#000000", "#ffffff");

fn beside_the_buttons_of(row: Area) -> Point {
    Point {
        x: row.x + 30.0,
        y: row.y + row.height / 2.0,
    }
}

fn move_to(others: &mut WorldWithOthers, point: Point) {
    others.world.move_to((point, &[]));
}

fn press_at(others: &mut WorldWithOthers, point: Point) {
    others.world.press_at(1, (point, &[]));
}

#[test]
fn a_row_of_another_computer_and_its_button_have_the_hand() {
    let mut others = opened(&[AT_WORK], WINDOW);
    let row = beside_the_buttons_of(place(&others, AT_WORK));
    let button = middle_of(after(&others, (AT_WORK, MANAGE)));
    let sentence = middle_of(place(&others, A_SENTENCE));
    let of_no_press = beside_the_buttons_of(row_in_the_settings(&others, OWN_DEVICES).0);
    let shapes =
        [row, sentence, button, of_no_press].map(|point| shape_at(&mut others.world, point));
    let [hand, arrow] = [ShapeOfTheMouse::Hand, ShapeOfTheMouse::Arrow];
    assert_eq!(shapes, [hand, arrow, hand, arrow]);
}

#[test]
fn the_field_for_the_name_of_an_organization_has_the_text_shape() {
    let mut others = opened(&[AT_WORK], WINDOW);
    others.press(FOUND_AN_ORGANIZATION);
    others.steps(2);
    let field = elements_of_the_panel(&others)[2].1;
    let over_it = shape_at(&mut others.world, middle_of(field));
    assert_eq!(over_it, ShapeOfTheMouse::Text);
}

#[test]
fn the_open_panel_leaves_the_arrow_to_what_lies_beside_its_box() {
    let mut others = WorldWithOthers::as_shipped(&[AT_WORK]);
    let row = Point {
        x: 10.0,
        ..middle_of_the_row(&others.world, "탭 2")
    };
    let terminal = others.world.area_of_the_terminal(0);
    let in_the_terminal = Point {
        x: terminal.x + terminal.width - 5.0,
        y: terminal.y + 50.0,
    };
    let points = [row, in_the_terminal];
    let without_the_panel = points.map(|point| shape_at(&mut others.world, point));
    let [hand, text] = [ShapeOfTheMouse::Hand, ShapeOfTheMouse::Text];
    assert_eq!(without_the_panel, [hand, text]);
    others.open_the_list();
    others.steps(2);
    assert_eq!(shape(&others.world), ShapeOfTheMouse::Arrow);
    let panel = whole_panel(&others);
    for point in points {
        assert!(!panel.holds(point), "{panel:?} {point:?}");
        let beside_it = shape_at(&mut others.world, point);
        assert_eq!(beside_it, ShapeOfTheMouse::Arrow);
    }
}

#[test]
fn a_row_has_two_grounds_whether_it_is_chosen_or_not() {
    for name in [THIS_COMPUTER, AT_WORK] {
        let mut others = with_the_terminal_colors(BLACK_ON_WHITE);
        let row = place(&others, name);
        let point = beside_the_buttons_of(row);
        move_to(&mut others, point);
        assert_eq!(color_inside(&others, row), Some(grey(0xd9)), "{name}");
        press_at(&mut others, point);
        assert_eq!(color_inside(&others, row), Some(grey(0xcc)), "{name}");
        assert_eq!(place(&others, name), row);
    }
}

#[test]
fn a_button_on_a_row_has_two_grounds_and_its_row_that_of_before() {
    let mut others = with_the_terminal_colors(BLACK_ON_WHITE);
    let row = place(&others, AT_WORK);
    let button = after(&others, (AT_WORK, MANAGE));
    let ground =
        |others: &WorldWithOthers| -> Vec<Color> { fills_of(last_picture(&others.world), button) };
    assert_eq!(ground(&others), []);
    move_to(&mut others, middle_of(button));
    assert_eq!(ground(&others), [grey(0xd9)]);
    assert_eq!(color_inside(&others, row), None);
    press_at(&mut others, middle_of(button));
    assert_eq!(ground(&others), [grey(0xcc)]);
    assert_eq!(color_inside(&others, row), None);
}

#[test]
fn a_row_that_takes_no_press_keeps_its_ground() {
    let mut others = with_the_terminal_colors(BLACK_ON_WHITE);
    let row = row_in_the_settings(&others, OWN_DEVICES).0;
    move_to(&mut others, beside_the_buttons_of(row));
    assert_eq!(color_inside(&others, row), None);
}

#[test]
fn a_button_under_the_open_panel_keeps_the_look_of_before() {
    let mut others = WorldWithOthers::as_shipped(&[AT_WORK]);
    others.world.tell_the_tabs(Vec::new());
    others.lets_the_elements_be_told();
    let place = others.world.session.app.place_of_the_terminals.unwrap();
    let told = areas_told_as(&others.world, "새 탭").into_iter();
    let mut over_the_terminals = told.filter(|area| place.holds(middle_of(*area)));
    let button = over_the_terminals.next().unwrap();
    let ground =
        |others: &WorldWithOthers| -> Vec<Color> { fills_of(last_picture(&others.world), button) };
    let before = ground(&others);
    move_to(&mut others, middle_of(button));
    assert_ne!(ground(&others), before);
    others.open_the_list();
    others.steps(2);
    move_to(&mut others, middle_of(button));
    assert_eq!(ground(&others), before);
}

#[test]
fn a_row_of_a_window_that_is_not_active_has_the_ground_of_before() {
    let mut others = with_the_terminal_colors(BLACK_ON_WHITE);
    let row = place(&others, AT_WORK);
    move_to(&mut others, beside_the_buttons_of(row));
    assert_eq!(color_inside(&others, row), Some(grey(0xd9)));
    others
        .world
        .change_the_window(|window| window.is_active = false);
    assert_eq!(color_inside(&others, row), None);
}

#[test]
fn a_row_whose_words_could_not_be_read_keeps_the_ground_of_before() {
    let mut others = with_the_terminal_colors(("#767676", "#ffffff"));
    for name in [THIS_COMPUTER, AT_WORK] {
        let row = place(&others, name);
        let before = color_inside(&others, row);
        move_to(&mut others, beside_the_buttons_of(row));
        assert_eq!(color_inside(&others, row), before, "{name}");
    }
}

#[test]
fn a_supporting_text_that_a_pressed_row_would_hide_has_the_color_of_the_text() {
    for (text, level) in [("#333333", 0x33), ("#2a2a2a", 0x2a)] {
        let mut others = with_the_terminal_colors((text, "#ffffff"));
        let digits = digits_of_this_computer(&others);
        assert_eq!(words_of(&others, &digits).color, grey(level));
        let row = place(&others, THIS_COMPUTER);
        press_at(&mut others, beside_the_buttons_of(row));
        assert_eq!(words_of(&others, &digits).color, grey(level));
    }
}
