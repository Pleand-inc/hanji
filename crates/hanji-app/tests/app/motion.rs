use std::time::{Duration, Instant};

use hanji_app::drawing::scene::Movement;
use hanji_app::motion::Motion;

const STEP: Duration = Duration::from_millis(250);
const BLINKS: Movement = Movement {
    has_a_turning_sign: false,
    has_a_blinking_cursor: true,
};
const TURNS: Movement = Movement {
    has_a_turning_sign: true,
    has_a_blinking_cursor: false,
};

#[test]
fn a_sign_turns_through_eight_steps_of_a_quarter_second() {
    let began = Instant::now();
    let motion = Motion::from(began);
    let steps: Vec<u8> = (0..10)
        .map(|count| motion.step(began + STEP * count).of_the_signs)
        .collect();
    assert_eq!(steps, [0, 1, 2, 3, 4, 5, 6, 7, 0, 1]);
}

#[test]
fn the_cursor_goes_and_comes_with_a_step_of_the_signs() {
    let began = Instant::now();
    let motion = Motion::from(began);
    let is_drawn: Vec<bool> = (0..6)
        .map(|count| motion.step(began + STEP * count).is_the_cursor_drawn)
        .collect();
    assert_eq!(is_drawn, [true, true, false, false, true, true]);
}

#[test]
fn the_cursor_stands_still_10_seconds_after_the_last_key_or_output() {
    let began = Instant::now();
    let mut motion = Motion::from(began);
    let last_use = began + Duration::from_secs(3);
    motion.note_a_key_or_output(last_use);
    let before = last_use + Duration::from_millis(9_500);
    assert!(!motion.step(before).is_the_cursor_drawn);
    assert!(motion.next_change(BLINKS, before).is_some());
    let after = last_use + Duration::from_millis(10_500);
    assert!(motion.step(after).is_the_cursor_drawn);
    assert_eq!(motion.next_change(BLINKS, after), None);
}

#[test]
fn the_next_change_is_the_next_step_while_something_moves() {
    let began = Instant::now();
    let motion = Motion::from(began);
    let now = began + Duration::from_millis(300);
    let next = Some(began + STEP * 2);
    assert_eq!(motion.next_change(TURNS, now), next);
    assert_eq!(motion.next_change(BLINKS, now), next);
    assert_eq!(motion.next_change(Movement::default(), now), None);
}
