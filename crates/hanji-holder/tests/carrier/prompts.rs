use hanji_holder::carrier::{Cut, Happened};

use crate::world::{Driven, carrier_to_a_relay_that, carrier_to_nobody, welcome};

fn began_at_once(happened: &[Happened]) -> bool {
    matches!(happened, [Happened::AttemptBegan])
}

#[test]
fn an_attempt_that_the_person_asked_for_starts_at_once_and_sets_the_wait_back() {
    let mut driven = carrier_to_nobody();
    driven.fail_until_the_wait_is_the_longest();
    assert!(began_at_once(&driven.carrier.connect(driven.now)));
    let (_, wait) = driven.fails();
    assert!(wait <= 1_000, "{wait}");
}

#[test]
fn a_person_who_asks_during_an_attempt_starts_no_second_one_and_sets_the_wait_back() {
    let mut driven = carrier_to_nobody();
    driven.fail_until_the_wait_is_the_longest();
    driven.wait_for_the_next_attempt();
    assert!(driven.carrier.connect(driven.now).is_empty());
    let (_, wait) = driven.fails();
    assert!(wait <= 1_000, "{wait}");
}

#[test]
fn another_network_starts_an_attempt_at_once_and_sets_the_wait_back() {
    let mut driven = carrier_to_nobody();
    driven.fail_until_the_wait_is_the_longest();
    let wait = driven.carrier.wakes_at().unwrap() - driven.now;
    driven.now += 9_999;
    assert!(driven.carrier.the_network_changed(driven.now).is_empty());
    assert_eq!(driven.carrier.wakes_at(), Some(driven.now - 9_999 + wait));
    driven.now += 1;
    assert!(began_at_once(
        &driven.carrier.the_network_changed(driven.now)
    ));
    let (_, wait) = driven.fails();
    assert!(wait <= 1_000, "{wait}");
}

fn end_the_attempts_that_are_due(driven: &mut Driven) {
    while driven.carrier.descriptor().is_some() || driven.carrier.wakes_at().unwrap() <= driven.now
    {
        driven.next();
    }
}

#[test]
fn a_network_that_changes_each_second_for_a_minute_starts_at_most_six_attempts() {
    let mut driven = carrier_to_nobody();
    driven.fail_until_the_wait_is_the_longest();
    driven.now += 10_000;
    let mut attempts = 0;
    for _ in 0..60 {
        attempts += driven.carrier.the_network_changed(driven.now).len();
        end_the_attempts_that_are_due(&mut driven);
        driven.now += 1_000;
    }
    assert!((1..=6).contains(&attempts), "{attempts}");
}

#[test]
fn a_computer_that_wakes_takes_the_old_connection_as_cut_and_connects_at_once() {
    let mut hosts = Vec::new();
    let mut driven = carrier_to_a_relay_that(move |guest| hosts.push(welcome(guest)));
    driven.connect();
    driven.now += 3_600_000;
    let happened = driven.carrier.the_computer_woke(driven.now);
    let [
        Happened::Cut {
            why: Cut::Slept,
            next_attempt_at,
        },
        Happened::AttemptBegan,
    ] = happened[..]
    else {
        panic!("{happened:?}");
    };
    assert_eq!(next_attempt_at, Some(driven.now));
    driven.is_connected_next();
}

#[test]
fn a_computer_that_wakes_ends_a_wait_and_an_attempt_from_before_its_sleep() {
    let mut driven = carrier_to_nobody();
    driven.fail_until_the_wait_is_the_longest();
    assert!(began_at_once(&driven.carrier.the_computer_woke(driven.now)));
    driven.now += 10_000;
    assert!(began_at_once(&driven.carrier.the_computer_woke(driven.now)));
    let (_, wait) = driven.fails();
    assert!(wait <= 1_000, "{wait}");
}

#[test]
fn a_wake_that_is_reported_again_within_ten_seconds_starts_no_second_attempt() {
    let mut driven = carrier_to_nobody();
    driven.fail_until_the_wait_is_the_longest();
    assert!(began_at_once(&driven.carrier.the_computer_woke(driven.now)));
    let ends_at = driven.carrier.wakes_at();
    driven.now += 3_000;
    assert!(driven.carrier.the_computer_woke(driven.now).is_empty());
    assert_eq!(driven.carrier.wakes_at(), ends_at);
    driven.fails();
    let next_attempt_at = driven.carrier.wakes_at();
    driven.now += 1;
    assert!(driven.carrier.the_computer_woke(driven.now).is_empty());
    assert_eq!(driven.carrier.wakes_at(), next_attempt_at);
}

#[test]
fn a_connection_that_was_made_after_a_wake_stays_when_the_wake_is_reported_again() {
    let mut hosts = Vec::new();
    let mut driven = carrier_to_a_relay_that(move |guest| hosts.push(welcome(guest)));
    driven.connect();
    assert_eq!(driven.carrier.the_computer_woke(driven.now).len(), 2);
    driven.is_connected_next();
    driven.now += 9_999;
    assert!(driven.carrier.the_computer_woke(driven.now).is_empty());
    assert!(driven.carrier.is_connected());
}

#[test]
fn a_device_that_is_at_rest_is_not_brought_back_by_a_wake_or_another_network() {
    let mut driven = carrier_to_nobody();
    assert!(driven.carrier.the_computer_woke(driven.now).is_empty());
    assert!(driven.carrier.the_network_changed(driven.now).is_empty());
    assert_eq!(driven.carrier.wakes_at(), None);
}

#[test]
fn an_open_connection_stays_when_the_network_changes_or_the_person_asks() {
    let mut hosts = Vec::new();
    let mut driven = carrier_to_a_relay_that(move |guest| hosts.push(welcome(guest)));
    driven.connect();
    driven.now += 10_000;
    assert!(driven.carrier.the_network_changed(driven.now).is_empty());
    assert!(driven.carrier.connect(driven.now).is_empty());
    assert!(driven.carrier.is_connected());
}
