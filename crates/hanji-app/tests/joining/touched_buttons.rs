#![cfg(test)]

use hanji_app::own_look::{OwnLook, Touch};
use hanji_configuration::contrast::contrast_of;
use hanji_configuration::pipe::picture::Item;
use hanji_configuration::pipe::shape::{Area, Color, Point, Size};
use hanji_configuration::pipe::told::{Appearance, Button, Mouse, MousePhase, Told};

use crate::as_shipped::middle_of;
use crate::drawn::{PLAIN_WINDOW, described, fills_of, last_picture, opaque};
use crate::holder_of_a_test::HolderOfATest;
use crate::shapes_of_the_mouse::{
    areas_told_as, during_a_try, is_asked_about_a_paste, tells_a_notice, without_a_holder,
};
use crate::world::{World, cell, tabs};

const CANCEL: &str = "취소";
const PASTE: &str = "붙여넣기";
const TRY_AGAIN: &str = "다시 시도";
const LEAST_CONTRAST: f64 = 4.5;
const SMALL_WINDOW: Size = Size {
    width: 440.0,
    height: 90.0,
};

const fn grey(level: u8) -> Color {
    opaque(level, level, level)
}

fn on_white(text: &str) -> World {
    let look = format!(
        "(set-options! :light-colors (table :background \"#ffffff\" :foreground \"{text}\"))"
    );
    described((tabs(1), &look), [PLAIN_WINDOW, "(row)", "(row)"])
}

fn asking(text: &str) -> World {
    let mut world = on_white(text);
    is_asked_about_a_paste(&mut world);
    world.wait(1_000);
    world
}

fn button(world: &World, label: &str) -> Area {
    let [area] = areas_told_as(world, label).try_into().unwrap();
    area
}

fn items(world: &World) -> Vec<Item> {
    last_picture(world).items.clone()
}

fn is_the_fill_of(item: &Item, wanted: Area) -> bool {
    matches!(item, Item::Fill { area, .. } if *area == wanted)
}

fn items_beside_the_ground_of(world: &World, wanted: Area) -> Vec<Item> {
    let mut items = items(world);
    items.retain(|item| !is_the_fill_of(item, wanted));
    items
}

fn grounds_under_the_pointer_and_pressed(world: &mut World, wanted: Area) -> [Vec<Color>; 2] {
    let point = middle_of(wanted);
    world.move_to((point, &[]));
    let under_the_pointer = fills_of(last_picture(world), wanted);
    world.press_at(1, (point, &[]));
    [under_the_pointer, fills_of(last_picture(world), wanted)]
}

#[test]
fn a_button_that_is_not_the_first_choice_has_two_grounds_and_the_rest_stays() {
    let mut world = asking("#000000");
    let cancel = button(&world, CANCEL);
    let before = items(&world);
    assert_eq!(fills_of(last_picture(&world), cancel), []);
    let grounds = grounds_under_the_pointer_and_pressed(&mut world, cancel);
    assert_eq!(grounds, [[grey(0xd9)], [grey(0xcc)]]);
    assert_eq!(items_beside_the_ground_of(&world, cancel), before);
}

#[test]
fn a_first_choice_has_two_grounds_and_the_rest_stays() {
    let mut world = asking("#000000");
    let paste = button(&world, PASTE);
    let before = items_beside_the_ground_of(&world, paste);
    assert_eq!(fills_of(last_picture(&world), paste), [grey(0)]);
    let grounds = grounds_under_the_pointer_and_pressed(&mut world, paste);
    assert_eq!(grounds, [[grey(0x26)], [grey(0x40)]]);
    assert_eq!(items_beside_the_ground_of(&world, paste), before);
}

#[test]
fn the_button_of_an_empty_window_and_that_of_one_without_a_holder_have_the_grounds_of_a_first_choice()
 {
    let mut empty = World::of(tabs(1));
    empty.tell_the_tabs(Vec::new());
    empty.wait(1_000);
    let cases = vec![(empty, "새 탭"), (without_a_holder(), TRY_AGAIN)];
    for (mut world, label) in cases {
        let place = button(&world, label);
        let grounds = grounds_under_the_pointer_and_pressed(&mut world, place);
        assert_eq!(grounds, [[grey(0x27)], [grey(0x40)]], "{label}");
    }
}

#[test]
fn a_notice_has_another_ground_under_the_pointer_and_is_gone_at_the_press() {
    let mut world = on_white("#000000");
    let point = tells_a_notice(&mut world);
    let notice = world.area_of_the_notice().unwrap();
    let grounds = [point, cell(3, 20), point].map(|point| {
        world.move_to((point, &[]));
        fills_of(last_picture(&world), notice)
    });
    assert_eq!(grounds, [[grey(0x26)], [grey(0)], [grey(0x26)]]);
    world.press_at(1, (point, &[]));
    assert_eq!(world.notice(), None);
    assert_eq!(fills_of(last_picture(&world), notice), []);
}

#[test]
fn a_button_that_the_press_leaves_has_the_look_of_before() {
    let mut world = asking("#000000");
    let before = items(&world);
    let cancel = button(&world, CANCEL);
    world.press_at(1, (middle_of(cancel), &[]));
    assert_ne!(items(&world), before);
    world.drag_to((cell(3, 1), &[]));
    assert_eq!(items(&world), before);
}

#[test]
fn a_press_that_is_not_one_of_the_button_leaves_the_ground_for_the_pointer() {
    let mut world = asking("#000000");
    let cancel = button(&world, CANCEL);
    let press = world.mouse((MousePhase::Press, 1), middle_of(cancel));
    world.tell(Told::Mouse(Mouse {
        button: Button::Right,
        ..press
    }));
    assert_eq!(fills_of(last_picture(&world), cancel), [grey(0xd9)]);

    let mut world = asking("#000000");
    world.press_at(1, (cell(3, 1), &[]));
    world.drag_to((middle_of(cancel), &[]));
    assert_eq!(fills_of(last_picture(&world), cancel), [grey(0xd9)]);
}

#[test]
fn a_button_under_a_notice_has_the_look_of_before() {
    let mut world = World::of(tabs(1));
    world.tell_the_tabs(Vec::new());
    world.change_the_window(|window| window.size = SMALL_WINDOW);
    tells_a_notice(&mut world);
    world.wait(1_000);
    let button = button(&world, "새 탭");
    let notice = world.area_of_the_notice().unwrap();
    let point = Point {
        x: button.x + button.width - 2.0,
        y: button.y.max(notice.y) + 1.0,
    };
    assert!(
        button.holds(point) && notice.holds(point),
        "{button:?} {notice:?}"
    );
    let before = fills_of(last_picture(&world), button);
    assert_eq!(before.len(), 1);
    world.move_to((point, &[]));
    assert_eq!(fills_of(last_picture(&world), button), before);
}

#[test]
fn a_button_and_a_notice_of_a_window_that_is_not_active_have_the_look_of_before() {
    let mut told = on_white("#000000");
    let on_the_notice = tells_a_notice(&mut told);
    let asked = asking("#000000");
    let on_the_button = middle_of(button(&asked, CANCEL));
    let cases = vec![(told, on_the_notice), (asked, on_the_button)];
    for (mut world, point) in cases {
        let before = items(&world);
        world.move_to((point, &[]));
        assert_ne!(items(&world), before);
        world.change_the_window(|window| window.is_active = false);
        let ground = |items: Vec<Item>| -> Vec<Item> {
            let holds = |area: &Area| area.holds(point);
            let fills = items.into_iter();
            fills
                .filter(|item| matches!(item, Item::Fill { area, .. } if holds(area)))
                .collect()
        };
        assert_eq!(ground(items(&world)), ground(before));
    }
}

#[test]
fn every_ground_of_the_shipped_looks_can_be_read_on() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(1)));
    for appearance in [Appearance::Light, Appearance::Dark] {
        world.change_the_window(|window| window.appearance = appearance);
        let look = OwnLook::of(&world.session.app.colors().unwrap());
        for touch in [Touch::UnderThePointer, Touch::Pressed] {
            let ground = look.ground_of(touch).unwrap();
            let of_a_first_choice = look.ground_of_a_first_choice(touch);
            assert_ne!(of_a_first_choice, look.text);
            for (words, ground) in [
                (look.text, ground),
                (look.quiet_text, ground),
                (look.background, of_a_first_choice),
            ] {
                assert!(contrast_of(words, ground) >= LEAST_CONTRAST);
            }
        }
    }
}

#[test]
fn buttons_and_a_notice_whose_words_could_not_be_read_keep_the_look_of_before() {
    let mut told = on_white("#767676");
    let on_the_notice = tells_a_notice(&mut told);
    let before = items(&told);
    told.move_to((on_the_notice, &[]));
    assert_eq!(items(&told), before);

    let mut asked = asking("#767676");
    let before = items(&asked);
    for label in [CANCEL, PASTE] {
        let point = middle_of(button(&asked, label));
        asked.move_to((point, &[]));
        assert_eq!(items(&asked), before, "{label}");
    }
}

#[test]
fn a_button_whose_words_could_not_be_read_when_it_is_pressed_keeps_the_ground_for_the_pointer() {
    let mut world = asking("#666666");
    let cancel = button(&world, CANCEL);
    let grounds = grounds_under_the_pointer_and_pressed(&mut world, cancel);
    assert_eq!(grounds, [[grey(0xe8)], [grey(0xe8)]]);
}

#[test]
fn the_button_of_a_try_that_runs_does_not_change_under_the_pointer() {
    let mut world = during_a_try();
    let button = button(&world, TRY_AGAIN);
    let before = fills_of(last_picture(&world), button);
    assert_eq!(before, [grey(0x7f)]);
    world.move_to((middle_of(button), &[]));
    assert_eq!(fills_of(last_picture(&world), button), before);
}
