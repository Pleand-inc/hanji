#![cfg(test)]

use hanji_configuration::pipe::shape::{Area, Color, Point, Size};
use hanji_configuration::pipe::told::{Button, Modifier, Modifiers, Mouse, MousePhase, Told};

use crate::as_shipped::middle_of;
use crate::drawn::{PLAIN_WINDOW, area, described, fills_of, last_picture, opaque};
use crate::elsewhere::world_with_others::{AT_WORK, WorldWithOthers};
use crate::holder_of_a_test::HolderOfATest;
use crate::settings::shown::opened_with;
use crate::shapes_of_the_mouse::{areas_told_as, is_asked_about_a_paste, tells_a_notice};
use crate::world::{World, cell, row_of_the_list, tabs};

const WITH_BOTH_COLORS: &str = r##"
(scroll
  (map (lambda (tab)
         (row :height 20 :hover-background "#334455" :pressed-background "#112233"
              :on-click (list 'show (get tab :id)) :moves-tab (get tab :id)
           (text (get tab :name))))
       (get view :tabs)))"##;
const WITH_THE_COLOR_FOR_THE_POINTER: &str = r##"
(scroll
  (map (lambda (tab)
         (row :height 20 :hover-background "#334455" :on-click (list 'show (get tab :id))
           (text (get tab :name))))
       (get view :tabs)))"##;
const SMALL_WINDOW: Size = Size {
    width: 460.0,
    height: 100.0,
};
const UNDER_THE_POINTER: Color = opaque(0x33, 0x44, 0x55);
const PRESSED: Color = opaque(0x11, 0x22, 0x33);
const PRESSED_AS_SHIPPED: Color = opaque(0xcf, 0xcf, 0xd8);

fn listed(list: &str) -> World {
    described((tabs(3), ""), [PLAIN_WINDOW, "(row)", list])
}

fn second_row() -> (Area, Point) {
    (area((0.0, 50.0), (200.0, 20.0)), row_of_the_list(1))
}

fn colors_of(world: &World, row: Area) -> Vec<Color> {
    fills_of(last_picture(world), row)
}

fn press_with(world: &mut World, (point, change): (Point, impl FnOnce(&mut Mouse))) {
    let mut mouse = world.mouse((MousePhase::Press, 1), point);
    change(&mut mouse);
    world.tell(Told::Mouse(mouse));
}

#[test]
fn a_row_has_its_color_for_a_press_until_the_release_and_nothing_moves() {
    let mut world = listed(WITH_BOTH_COLORS);
    let (row, point) = second_row();
    let areas = |world: &World| -> Vec<Area> {
        let elements = world.elements().iter();
        elements.map(|element| element.area).collect()
    };
    let before = areas(&world);
    world.move_to((point, &[]));
    assert_eq!(colors_of(&world, row), [UNDER_THE_POINTER]);
    world.press_at(1, (point, &[]));
    assert_eq!(colors_of(&world, row), [PRESSED]);
    assert_eq!(areas(&world), before);
    world.let_go_at(1, (point, &[]));
    assert_eq!(colors_of(&world, row), [UNDER_THE_POINTER]);
    assert_eq!(areas(&world), before);
    assert_eq!(world.shown_tab(), Some(2));
}

#[test]
fn a_button_that_the_pressed_pointer_leaves_has_its_color_again_when_it_comes_back() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(1)));
    world.wait(10_000);
    let [button] = areas_told_as(&world, "새 탭").try_into().unwrap();
    let above = Point {
        y: button.y - 40.0,
        ..middle_of(button)
    };
    let without_the_pointer = colors_of(&world, button);
    world.press_at(1, (middle_of(button), &[]));
    let mut colors = vec![colors_of(&world, button)];
    for point in [above, middle_of(button)] {
        world.drag_to((point, &[]));
        colors.push(colors_of(&world, button));
    }
    let pressed = vec![PRESSED_AS_SHIPPED];
    assert_eq!(colors, [pressed.clone(), without_the_pointer, pressed]);
}

#[test]
fn a_node_without_a_color_for_a_press_keeps_that_for_the_pointer() {
    let mut world = listed(WITH_THE_COLOR_FOR_THE_POINTER);
    let (row, point) = second_row();
    world.press_at(1, (point, &[]));
    assert_eq!(colors_of(&world, row), [UNDER_THE_POINTER]);
}

#[test]
fn a_press_that_is_no_click_leaves_the_color_for_the_pointer() {
    let changes: [fn(&mut Mouse); 2] = [
        |mouse| mouse.button = Button::Right,
        |mouse| mouse.modifiers = Modifiers::of(&[Modifier::Control]),
    ];
    for change in changes {
        let mut world = listed(WITH_BOTH_COLORS);
        let (row, point) = second_row();
        press_with(&mut world, (point, change));
        assert_eq!(colors_of(&world, row), [UNDER_THE_POINTER]);
    }
}

#[test]
fn a_press_that_began_in_a_terminal_gives_a_row_the_color_for_the_pointer() {
    let mut world = listed(WITH_BOTH_COLORS);
    let (row, point) = second_row();
    world.press_at(1, (cell(3, 3), &[]));
    world.drag_to((point, &[]));
    assert_eq!(colors_of(&world, row), [UNDER_THE_POINTER]);
}

#[test]
fn a_dragged_row_has_the_color_for_the_pointer() {
    let mut world = listed(WITH_BOTH_COLORS);
    let (row, point) = second_row();
    world.press_at(1, (point, &[]));
    assert_eq!(colors_of(&world, row), [PRESSED]);
    world.drag_to((row_of_the_list(2), &[]));
    assert_eq!(colors_of(&world, row), [UNDER_THE_POINTER]);
}

#[test]
fn a_row_under_a_question_keeps_its_background() {
    let mut world = listed(WITH_BOTH_COLORS);
    let (row, point) = second_row();
    is_asked_about_a_paste(&mut world);
    world.move_to((point, &[]));
    assert_eq!(colors_of(&world, row), []);
}

#[test]
fn a_button_of_the_settings_keeps_its_background_under_a_notice() {
    let mut world = opened_with(tabs(1), &[]);
    world.change_the_window(|window| window.size = SMALL_WINDOW);
    tells_a_notice(&mut world);
    world.wait(1_000);
    let [button] = areas_told_as(&world, "닫기").try_into().unwrap();
    let on_both = Point {
        x: button.x + 2.0,
        y: button.y + button.height - 2.0,
    };
    let notice = world.area_of_the_notice().unwrap();
    assert!(notice.holds(on_both), "{notice:?} {button:?}");
    let before = colors_of(&world, button);
    world.move_to((on_both, &[]));
    assert_eq!(colors_of(&world, button), before);
    world.click_the_notice();
    world.move_to((on_both, &[]));
    assert_ne!(colors_of(&world, button), before);
}

#[test]
fn a_row_under_the_panel_of_the_computers_keeps_its_background() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let (row, point) = second_row();
    others.world.move_to((point, &[]));
    assert_eq!(colors_of(&others.world, row), [UNDER_THE_POINTER]);
    others.open_the_list();
    others.steps(2);
    others.world.move_to((point, &[]));
    assert_eq!(colors_of(&others.world, row), []);
}

#[test]
fn a_row_of_a_window_that_is_not_active_any_more_keeps_its_background() {
    let mut world = listed(WITH_BOTH_COLORS);
    let (row, point) = second_row();
    world.move_to((point, &[]));
    assert_eq!(colors_of(&world, row), [UNDER_THE_POINTER]);
    world.change_the_window(|window| window.is_active = false);
    assert_eq!(colors_of(&world, row), []);
}
