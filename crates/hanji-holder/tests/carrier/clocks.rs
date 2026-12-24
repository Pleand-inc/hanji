use std::time::{Duration, Instant};

use hanji_holder::carrier::{Sleeps, now};

#[test]
fn a_clock_that_ran_ahead_of_the_time_awake_tells_a_sleep_once() {
    let (awake, all) = (Instant::now(), Duration::from_hours(9));
    let look_after = |awake_for: u64, asleep_for: u64| {
        Sleeps::seen_at(
            awake + Duration::from_millis(awake_for),
            all + Duration::from_millis(awake_for + asleep_for),
        )
    };
    let mut sleeps = look_after(0, 0);
    assert!(!sleeps.are_followed_by(look_after(500, 0)));
    assert!(sleeps.are_followed_by(look_after(1_000, 3_600_000)));
    assert!(!sleeps.are_followed_by(look_after(1_500, 3_600_000)));
}

#[test]
fn an_awake_computer_did_not_wake_and_its_clock_goes_on() {
    let mut sleeps = Sleeps::from_now_on();
    let before = now();
    crate::world::for_a_moment();
    assert!(now() >= before + 50);
    assert!(!sleeps.the_computer_woke());
}
