#![cfg(test)]

use hanji_window::quick_terminal::waiting::PressesAfterTheKeysBefore;
use hanji_window::typing::Held;

const NOTHING: Held = Held {
    shift: false,
    control: false,
    alt: false,
};
const CONTROL: Held = Held {
    control: true,
    ..NOTHING
};
const CONTROL_AND_ALT: Held = Held {
    alt: true,
    ..CONTROL
};

fn one_press_with(held: Held) -> PressesAfterTheKeysBefore {
    let mut presses = PressesAfterTheKeysBefore::default();
    presses.add(held);
    presses
}

#[test]
fn a_press_waits_until_each_of_its_modifiers_has_come_after_the_letters_struck_before() {
    let mut presses = one_press_with(CONTROL_AND_ALT);
    for held_after_a_message in [NOTHING, CONTROL] {
        assert!(!presses.come_with(held_after_a_message));
        assert_eq!(presses.take_those_that_may_go(), 0);
    }
    assert!(presses.come_with(CONTROL_AND_ALT));
    assert_eq!(presses.take_those_that_may_go(), 1);
}

#[test]
fn a_press_may_still_go_when_its_modifiers_were_let_go_of_after_they_came() {
    let mut presses = one_press_with(CONTROL_AND_ALT);
    assert!(presses.come_with(CONTROL_AND_ALT));
    assert!(!presses.come_with(NOTHING));
    assert_eq!(presses.take_those_that_may_go(), 1);
}

#[test]
fn a_press_of_a_key_without_a_modifier_waits_for_none() {
    let mut presses = one_press_with(NOTHING);
    assert!(presses.come_with(NOTHING));
    assert_eq!(presses.take_those_that_may_go(), 1);
}

#[test]
fn a_press_whose_modifiers_never_come_goes_at_the_end_of_the_longest_wait() {
    let mut presses = one_press_with(CONTROL_AND_ALT);
    assert_eq!(presses.take_all(), 1);
    assert_eq!(presses.take_all(), 0);
}

#[test]
fn two_presses_that_wait_go_together_and_once() {
    let mut presses = one_press_with(CONTROL_AND_ALT);
    presses.add(CONTROL_AND_ALT);
    assert!(presses.come_with(CONTROL_AND_ALT));
    assert_eq!(presses.take_those_that_may_go(), 2);
    assert!(!presses.come_with(CONTROL_AND_ALT));
    assert_eq!(presses.take_those_that_may_go(), 0);
}
