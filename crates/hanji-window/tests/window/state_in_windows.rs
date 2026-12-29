#![cfg(test)]

use std::iter::from_fn;
use std::num::NonZeroU16;

use hanji_window::extent::Extent;
use hanji_window::state_in_windows::{FollowedState, Part};

const PICTURE: Extent = Extent {
    width: 1200,
    height: 800,
};

fn dots(number: u16) -> NonZeroU16 {
    NonZeroU16::new(number).unwrap()
}

fn state_of_a_new_window() -> [Part; 6] {
    [
        Part::TheMouse { is_here: false },
        Part::AMenu { is_open: false },
        Part::TheKeyboard { is_here: false },
        Part::TheDotsOfAnInch(dots(96)),
        Part::ThePicture(None),
        Part::ADrag { goes_on: false },
    ]
}

fn another_state() -> [Part; 6] {
    [
        Part::TheMouse { is_here: true },
        Part::AMenu { is_open: true },
        Part::TheKeyboard { is_here: true },
        Part::TheDotsOfAnInch(dots(144)),
        Part::ThePicture(Some(PICTURE)),
        Part::ADrag { goes_on: true },
    ]
}

fn changes_in(now: [Part; 6], followed: &mut FollowedState) -> Vec<Part> {
    from_fn(|| followed.take_the_first_change_in(now)).collect()
}

#[test]
fn a_new_window_has_nothing_and_is_not_shown() {
    let mut followed = FollowedState::of_a_new_window(dots(96));
    assert_eq!(changes_in(state_of_a_new_window(), &mut followed), []);
}

#[test]
fn each_part_that_differs_is_a_change_once_in_the_order_of_the_answer() {
    let mut followed = FollowedState::of_a_new_window(dots(96));
    for now in [another_state(), state_of_a_new_window()] {
        assert_eq!(changes_in(now, &mut followed), now);
        assert_eq!(changes_in(now, &mut followed), []);
    }
}

#[test]
fn a_part_that_changed_again_before_the_last_change_was_taken_is_followed_too() {
    let mut followed = FollowedState::of_a_new_window(dots(96));
    let first = followed.take_the_first_change_in(another_state());
    assert_eq!(first, Some(Part::TheMouse { is_here: true }));
    let mouse_gone_again = state_of_a_new_window();
    assert_eq!(
        changes_in(mouse_gone_again, &mut followed),
        [Part::TheMouse { is_here: false }]
    );
}
