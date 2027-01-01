#![cfg(test)]

use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::{Button, Modifier, Modifiers, Mouse, MousePhase};
use hanji_window::pixel::Pixel;
use hanji_window::pointing::{Pointing, Seen};
use hanji_window::presses::{AreaOfADoubleClick, DoubleClick};
use hanji_window::said::Said;
use hanji_window::typing::Held;

const LONGEST: DoubleClick = DoubleClick {
    milliseconds: 500,
    area: AreaOfADoubleClick {
        width: 4,
        height: 4,
    },
};

const NOTHING_HELD: Held = Held {
    shift: false,
    control: false,
    alt: false,
};

const SEEN: Seen = Seen {
    pixel: Pixel { x: 30, y: 60 },
    scale: 1.0,
    held: NOTHING_HELD,
    milliseconds: 700,
};

const OUTSIDE: Seen = Seen {
    pixel: Pixel { x: -90, y: 60 },
    milliseconds: 900,
    ..SEEN
};

const IS_ACTIVE: bool = true;

fn told(phase: MousePhase, (button, clicks): (Button, u8), seen: Seen) -> Said {
    Said::Mouse(Mouse {
        phase,
        button,
        clicks,
        modifiers: Modifiers::default(),
        point: Point {
            x: seen.pixel.x.into(),
            y: seen.pixel.y.into(),
        },
        milliseconds: seen.milliseconds,
    })
}

fn mouse_of(said: &Said) -> Mouse {
    let Said::Mouse(mouse) = said else {
        panic!("the mouse was awaited of {said:?}");
    };
    *mouse
}

fn with(button: Button) -> Pointing {
    let mut pointing = Pointing::default();
    pointing.press((button, SEEN), LONGEST);
    pointing
}

#[test]
fn a_press_and_its_release_are_told_with_their_button_count_place_and_time() {
    for button in [Button::Left, Button::Right, Button::Middle] {
        let mut pointing = Pointing::default();
        assert_eq!(
            pointing.press((button, SEEN), LONGEST),
            told(MousePhase::Press, (button, 1), SEEN)
        );
        assert!(pointing.holds_a_button());
        assert_eq!(
            pointing.release(button, OUTSIDE),
            Some(told(MousePhase::Release, (button, 1), OUTSIDE))
        );
        assert!(!pointing.holds_a_button());
    }
}

#[test]
fn a_second_press_and_its_drag_and_release_hold_the_count_two() {
    let mut pointing = with(Button::Left);
    pointing.release(Button::Left, SEEN);
    let mut said = vec![pointing.press((Button::Left, SEEN), LONGEST)];
    said.extend(pointing.move_to(OUTSIDE, IS_ACTIVE));
    said.extend(pointing.release(Button::Left, OUTSIDE));
    let counts: Vec<u8> = said.iter().map(|said| mouse_of(said).clicks).collect();
    assert_eq!(counts, [2, 2, 2]);
}

#[test]
fn a_place_is_told_in_points_of_the_scale() {
    let seen = Seen { scale: 1.5, ..SEEN };
    let said = Pointing::default().press((Button::Left, seen), LONGEST);
    assert_eq!(mouse_of(&said).point, Point { x: 20.0, y: 40.0 });
}

#[test]
fn the_held_keys_are_told_as_a_key_tells_them() {
    let shift = Held {
        shift: true,
        ..NOTHING_HELD
    };
    let control_and_shift = Held {
        control: true,
        ..shift
    };
    for (held, modifier) in [
        (shift, Modifier::Shift),
        (control_and_shift, Modifier::Command),
    ] {
        let said = Pointing::default().press((Button::Left, Seen { held, ..SEEN }), LONGEST);
        assert_eq!(mouse_of(&said).modifiers, Modifiers::of(&[modifier]));
    }
}

#[test]
fn a_move_without_a_button_is_told_while_the_window_is_active_alone() {
    let mut pointing = Pointing::default();
    assert_eq!(
        pointing.move_to(SEEN, IS_ACTIVE),
        [told(MousePhase::Motion, (Button::Left, 0), SEEN)]
    );
    assert_eq!(pointing.move_to(OUTSIDE, !IS_ACTIVE), []);
}

#[test]
fn a_move_to_the_place_that_was_told_last_is_not_told_again() {
    let mut pointing = with(Button::Left);
    assert_eq!(pointing.move_to(SEEN, IS_ACTIVE), []);
    pointing.release(Button::Left, OUTSIDE);
    assert_eq!(pointing.move_to(OUTSIDE, IS_ACTIVE), []);
    let of_a_smaller_scale = Seen {
        scale: 0.5,
        ..OUTSIDE
    };
    assert_eq!(pointing.move_to(of_a_smaller_scale, IS_ACTIVE).len(), 1);
}

#[test]
fn a_move_is_told_where_a_silent_one_went_before_and_where_the_pointer_was_before_it_left() {
    let mut pointing = Pointing::default();
    pointing.move_to(SEEN, !IS_ACTIVE);
    assert_eq!(pointing.move_to(SEEN, IS_ACTIVE).len(), 1);
    pointing.leave();
    assert_eq!(pointing.move_to(SEEN, IS_ACTIVE).len(), 1);
}

#[test]
fn a_move_with_a_button_is_a_drag_of_each_held_button_also_outside_an_inactive_window() {
    let mut pointing = with(Button::Left);
    pointing.press((Button::Right, SEEN), LONGEST);
    assert_eq!(
        pointing.move_to(OUTSIDE, !IS_ACTIVE),
        [Button::Left, Button::Right].map(|button| told(MousePhase::Drag, (button, 1), OUTSIDE))
    );
}

#[test]
fn a_release_without_its_press_is_not_told() {
    let mut pointing = with(Button::Left);
    assert_eq!(pointing.release(Button::Right, SEEN), None);
    assert!(pointing.holds_a_button());
}

#[test]
fn the_awaited_press_activates_and_the_one_after_it_does_not() {
    let mut pointing = Pointing::default();
    pointing.await_the_press_that_activates(Button::Left);
    let phases = [(); 2].map(|()| {
        let said = pointing.press((Button::Left, SEEN), LONGEST);
        mouse_of(&said).phase
    });
    assert_eq!(phases, [MousePhase::PressThatActivates, MousePhase::Press]);
}

#[test]
fn the_pointer_leaves_while_no_button_is_held() {
    let mut pointing = with(Button::Left);
    assert_eq!(pointing.leave(), None);
    pointing.release(Button::Left, OUTSIDE);
    assert_eq!(pointing.leave(), Some(Said::ThePointerLeft));
    assert_eq!(pointing.leave(), None);
}

#[test]
fn the_leaving_is_told_after_a_turn_of_the_wheel_and_not_after_a_move_that_was_not_told() {
    let mut pointing = Pointing::default();
    pointing.move_to(SEEN, !IS_ACTIVE);
    assert_eq!(pointing.leave(), None);
    pointing.turn_the_wheel_at(Point { x: 30.0, y: 60.0 });
    assert_eq!(pointing.leave(), Some(Said::ThePointerLeft));
}

#[test]
fn a_mouse_that_is_taken_away_releases_each_held_button_where_the_pointer_was_last() {
    let mut pointing = with(Button::Left);
    pointing.press((Button::Right, SEEN), LONGEST);
    pointing.move_to(OUTSIDE, IS_ACTIVE);
    assert_eq!(
        pointing.lose_the_mouse(),
        [Button::Left, Button::Right].map(|button| told(MousePhase::Release, (button, 1), OUTSIDE))
    );
    assert!(!pointing.holds_a_button());
    assert_eq!(pointing.lose_the_mouse(), []);
}
