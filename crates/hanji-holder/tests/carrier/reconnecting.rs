use hanji_holder::carrier::{Cut, Waits};
use tungstenite::Message;

use crate::world::{Host, carrier_to_a_relay_that, close_with, welcome};

const HOUR: u64 = 3_600_000;

fn waits_that_grew_to_the_longest() -> Waits {
    let mut waits = Waits::default();
    while waits.after_a_failed_attempt() < 30_000 {}
    waits
}

#[test]
fn a_connection_that_the_relay_cut_is_made_again_within_a_second() {
    let mut is_the_first = true;
    let mut hosts = Vec::new();
    let mut driven = carrier_to_a_relay_that(move |guest| {
        let host = welcome(guest);
        if is_the_first {
            is_the_first = false;
            close_with(host, "");
        } else {
            hosts.push(host);
        }
    });
    driven.carrier.connect(driven.now);
    let (why, wait) = driven.fails();
    assert!(matches!(why, Cut::Closed(Some(4000))), "{why:?}");
    assert!((500..=1_000).contains(&wait), "{wait}");
    driven.wait_for_the_next_attempt();
    driven.is_connected_next();
}

#[test]
fn a_connection_that_ends_without_a_word_is_cut() {
    let mut driven = carrier_to_a_relay_that(|guest| drop(welcome(guest)));
    driven.carrier.connect(driven.now);
    let (why, _) = driven.fails();
    assert!(matches!(why, Cut::Broken(_)), "{why:?}");
}

#[test]
fn the_waits_of_many_devices_are_spread_over_the_whole_range() {
    let mut waits = waits_that_grew_to_the_longest();
    let mut drawn = [0; 10];
    for _ in 0..1_000 {
        let wait = waits.after_a_failed_attempt();
        assert!((30_000..=60_000).contains(&wait), "{wait}");
        drawn[usize::try_from((wait - 30_000) / 3_001).unwrap()] += 1;
    }
    assert!(drawn.iter().all(|count| *count > 50), "{drawn:?}");
}

#[test]
fn a_relay_that_is_gone_for_an_hour_gets_at_most_a_hundred_and_thirty_attempts() {
    for _ in 0..100 {
        let mut waits = Waits::default();
        let (mut passed, mut attempts) = (0, 0);
        while passed < HOUR {
            attempts += 1;
            passed += waits.after_a_failed_attempt();
        }
        assert!(attempts <= 130, "{attempts}");
    }
}

#[test]
fn the_waits_go_on_growing_when_each_connection_is_cut_after_five_seconds() {
    let mut waits = Waits::default();
    for longest in [1, 2, 4, 8, 16, 32, 60, 60] {
        let wait = waits.after_a_connection_of(5_000);
        assert!(
            (longest * 500..=longest * 1_000).contains(&wait),
            "{wait} of {longest}"
        );
    }
}

fn answer_each_ping_and_close_after_the_fourth(mut host: Host) {
    for _ in 0..4 {
        while !host.read().unwrap().is_ping() {}
        host.send(Message::Binary(vec![1].into())).unwrap();
    }
    close_with(host, "");
}

#[test]
fn a_connection_that_held_for_a_minute_sets_the_wait_back() {
    let mut refused = 0;
    let mut driven = carrier_to_a_relay_that(move |guest| {
        if refused < 7 {
            refused += 1;
            drop(guest);
        } else {
            answer_each_ping_and_close_after_the_fourth(welcome(guest));
        }
    });
    driven.carrier.connect(driven.now);
    for _ in 0..7 {
        driven.fails();
        driven.wait_for_the_next_attempt();
    }
    driven.is_connected_next();
    for _ in 0..3 {
        driven.now += 15_000;
        assert_eq!(driven.frames(1), [[1]]);
    }
    driven.now += 15_000;
    let (_, wait) = driven.fails();
    assert!(wait <= 1_000, "{wait}");
}

#[test]
fn a_device_that_left_makes_no_further_attempt() {
    let mut driven = carrier_to_a_relay_that(|guest| close_with(welcome(guest), ""));
    driven.carrier.connect(driven.now);
    driven.fails();
    driven.carrier.disconnect();
    assert_eq!(driven.carrier.wakes_at(), None);
    assert!(driven.carrier.descriptor().is_none());
    assert!(driven.carrier.turn(driven.now + HOUR).is_empty());
}

#[test]
fn a_device_that_leaves_an_open_connection_tells_the_relay() {
    let (told, tells) = std::sync::mpsc::channel();
    let mut driven = carrier_to_a_relay_that(move |guest| {
        let last = crate::world::read_to_the_end(&mut welcome(guest)).pop();
        told.send(last).unwrap();
    });
    driven.connect();
    driven.carrier.disconnect();
    assert!(!driven.carrier.is_connected());
    let last = tells
        .recv_timeout(std::time::Duration::from_secs(20))
        .unwrap();
    assert!(last.is_some_and(|message| message.is_close()));
}
