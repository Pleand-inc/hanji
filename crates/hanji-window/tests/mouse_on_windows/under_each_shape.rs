#![cfg(test)]

use std::thread;
use std::time::Duration;

use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::{Button, KeyPhase, Mouse, MousePhase, Told};
use winsafe::{GetDoubleClickTime, HwKbMouse, KEYBDINPUT, SendInput, co};

use super::{
    CORNER_BESIDE_IT, MORE_THAN_A_DOUBLE_CLICK, NOTCH, PLACE, PLACE_BEFORE_THE_WINDOW,
    POINT_BEFORE_THE_WINDOW, POINT_OF_THE_PLACE, TIME_IN_WHICH_A_MESSAGE_WOULD_COME, in_the_phase,
    is_told_in, picture_of, presses_and_releases, times_the_pointer_left, turned, with_the_mouse,
};
use crate::buttons::{click, press, release};
use crate::front::come_to_the_front;
use crate::mouse::PictureOnTheScreen;
use crate::orders::send_the_bytes;
use crate::shapes::{ARROW, HAND, Shape, TEXT, order_to_show, until_it_stands_under_the_pointer};
use crate::stage::{Stage, wait_until};

const EACH_SHAPE: [Shape; 3] = [HAND, TEXT, ARROW];
const ANOTHER_PLACE: (i32, i32) = (100, 110);
const POINT_OF_THE_OTHER_PLACE: Point = Point { x: 100.0, y: 110.0 };
const LETTERS_WITH_THEIR_CODES: [(u16, u16); 3] = [(0x1E, 0x00), (0x30, 0x0B), (0x2E, 0x08)];

fn show(stage: &Stage, shape: Shape) {
    send_the_bytes(stage, &order_to_show(shape));
    until_it_stands_under_the_pointer(shape);
}

fn told_of_the_mouse(stage: &Stage) -> Vec<Told> {
    stage
        .told()
        .into_iter()
        .filter_map(|told| {
            if let Told::Mouse(mouse) = told {
                return Some(Told::Mouse(Mouse {
                    milliseconds: 0,
                    ..mouse
                }));
            }
            matches!(told, Told::Wheel(_) | Told::ThePointerLeft).then_some(told)
        })
        .collect()
}

fn until_more_is_told_than(stage: &Stage, before: usize) {
    assert!(wait_until(|| told_of_the_mouse(stage).len() > before));
    thread::sleep(TIME_IN_WHICH_A_MESSAGE_WOULD_COME);
}

fn told_while(stage: &Stage, play: impl FnOnce()) {
    let before = told_of_the_mouse(stage).len();
    play();
    until_more_is_told_than(stage, before);
}

fn play_with_the_mouse((stage, picture): (&Stage, &PictureOnTheScreen)) -> Vec<Told> {
    thread::sleep(Duration::from_millis(GetDoubleClickTime().into()) + MORE_THAN_A_DOUBLE_CLICK);
    let before = told_of_the_mouse(stage).len();
    told_while(stage, || picture.point_at(ANOTHER_PLACE));
    for button in [Button::Left, Button::Middle, Button::Right] {
        told_while(stage, || click(button));
    }
    told_while(stage, || press(Button::Left));
    told_while(stage, || picture.point_at(PLACE_BEFORE_THE_WINDOW));
    told_while(stage, || release(Button::Left));
    told_while(stage, || picture.point_at(PLACE));
    turned(stage, NOTCH);
    told_of_the_mouse(stage).split_off(before)
}

fn phases_and_points(told: &[Told]) -> Vec<(MousePhase, Point)> {
    told.iter()
        .filter_map(|told| {
            let Told::Mouse(mouse) = told else {
                return None;
            };
            Some((mouse.phase, mouse.point))
        })
        .collect()
}

fn strike(scan_code: u16) {
    let moves = [co::KEYEVENTF::default(), co::KEYEVENTF::KEYUP].map(|way| {
        HwKbMouse::Kb(KEYBDINPUT {
            wVk: co::VK::default(),
            wScan: scan_code,
            dwFlags: co::KEYEVENTF::SCANCODE | way,
            time: 0,
            dwExtraInfo: 0,
        })
    });
    assert_eq!(SendInput(&moves).unwrap(), 2);
}

fn codes_of_the_pressed_keys(stage: &Stage) -> Vec<u16> {
    stage
        .told()
        .into_iter()
        .filter_map(|told| {
            let Told::Key(key) = told else {
                return None;
            };
            (key.phase == KeyPhase::Press).then_some(key.code)
        })
        .collect()
}

#[test]
fn moves_presses_a_drag_out_and_a_turn_are_told_alike_under_each_shape() {
    with_the_mouse("shapes-alike", |stage, picture| {
        assert!(is_told_in(stage, (MousePhase::Motion, POINT_OF_THE_PLACE)));
        let [under_the_hand, under_the_text_shape, under_the_arrow] = EACH_SHAPE.map(|shape| {
            show(stage, shape);
            play_with_the_mouse((stage, picture))
        });
        let there = POINT_OF_THE_OTHER_PLACE;
        assert_eq!(
            phases_and_points(&under_the_arrow),
            [
                (MousePhase::Motion, there),
                (MousePhase::Press, there),
                (MousePhase::Release, there),
                (MousePhase::Press, there),
                (MousePhase::Release, there),
                (MousePhase::Press, there),
                (MousePhase::Release, there),
                (MousePhase::Press, there),
                (MousePhase::Drag, POINT_BEFORE_THE_WINDOW),
                (MousePhase::Release, POINT_BEFORE_THE_WINDOW),
                (MousePhase::Motion, POINT_OF_THE_PLACE),
            ]
        );
        assert_eq!(under_the_hand, under_the_arrow);
        assert_eq!(under_the_text_shape, under_the_arrow);
    });
}

#[test]
fn the_pointer_that_leaves_is_told_once_under_each_shape() {
    with_the_mouse("shapes-left", |stage, picture| {
        assert!(is_told_in(stage, (MousePhase::Motion, POINT_OF_THE_PLACE)));
        for shape in EACH_SHAPE {
            show(stage, shape);
            thread::sleep(TIME_IN_WHICH_A_MESSAGE_WOULD_COME);
            let before = times_the_pointer_left(stage);
            told_while(stage, || picture.point_at(PLACE_BEFORE_THE_WINDOW));
            assert_eq!(times_the_pointer_left(stage), before + 1, "{shape:?}");
            told_while(stage, || picture.point_at(PLACE));
        }
    });
}

#[test]
fn a_shape_that_changes_under_a_pointer_that_stands_still_tells_the_app_nothing() {
    with_the_mouse("shapes-still", |stage, _| {
        assert!(is_told_in(stage, (MousePhase::Motion, POINT_OF_THE_PLACE)));
        thread::sleep(TIME_IN_WHICH_A_MESSAGE_WOULD_COME);
        let before = stage.told();
        for shape in EACH_SHAPE {
            show(stage, shape);
            thread::sleep(TIME_IN_WHICH_A_MESSAGE_WOULD_COME);
            assert_eq!(stage.told(), before, "{shape:?}");
        }
        assert!(stage.last_state(|_| true).is_active);
    });
}

#[test]
fn a_press_under_each_shape_activates_the_window_and_is_told_as_the_one_that_does() {
    with_the_mouse("shapes-activate", |stage, picture| {
        let other = Stage::open("shapes-beside");
        picture_of(&other, CORNER_BESIDE_IT);
        let is_active = || stage.last_state(|_| true).is_active;
        for (round, shape) in EACH_SHAPE.into_iter().enumerate() {
            come_to_the_front(&other);
            assert!(wait_until(|| !is_active()));
            picture.point_at(PLACE);
            show(stage, shape);

            click(Button::Left);
            let told = presses_and_releases(stage, 2 * (round + 1));
            let phases: Vec<MousePhase> = told[2 * round..].iter().map(|told| told.phase).collect();
            let awaited = [MousePhase::PressThatActivates, MousePhase::Release];
            assert_eq!(phases, awaited, "{shape:?}");
            assert!(wait_until(is_active));
        }
    });
}

#[test]
fn a_letter_typed_after_a_press_is_told_under_each_shape() {
    with_the_mouse("shapes-letters", |stage, _| {
        for (shape, (scan_code, code)) in EACH_SHAPE.into_iter().zip(LETTERS_WITH_THEIR_CODES) {
            show(stage, shape);
            let presses = in_the_phase(stage, MousePhase::Press).len();
            click(Button::Left);
            assert!(wait_until(|| {
                in_the_phase(stage, MousePhase::Press).len() > presses
            }));
            strike(scan_code);
            assert!(
                wait_until(|| codes_of_the_pressed_keys(stage).last() == Some(&code)),
                "{shape:?}"
            );
        }
    });
}
