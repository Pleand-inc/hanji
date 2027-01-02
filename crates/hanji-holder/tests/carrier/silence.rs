use std::sync::mpsc::channel;
use std::time::Duration;

use hanji_holder::carrier::{Cut, Happened};
use tungstenite::Message;

use crate::world::{Host, carrier_to_a_relay_that, carrier_to_nobody, welcome};

const LONGEST_TEST_WAIT: Duration = Duration::from_secs(20);

fn answer_each_ping_with_a_frame(mut host: Host) {
    while let Ok(message) = host.read() {
        if message.is_ping() {
            host.send(Message::Binary(vec![1].into())).unwrap();
        }
    }
}

#[test]
fn a_quiet_connection_is_pinged_and_goes_on() {
    let mut driven = carrier_to_a_relay_that(|guest| answer_each_ping_with_a_frame(welcome(guest)));
    driven.connect();
    for _ in 0..40 {
        driven.now += 14_999;
        assert!(driven.carrier.turn(driven.now).is_empty());
        driven.now += 1;
        assert_eq!(driven.carrier.wakes_at(), Some(driven.now));
        assert_eq!(driven.frames(1), [[1]]);
    }
}

#[test]
fn a_relay_that_says_nothing_for_forty_five_seconds_is_cut_off() {
    let (told, tells) = channel();
    let mut hosts = Vec::new();
    let mut driven = carrier_to_a_relay_that(move |guest| {
        hosts.push(welcome(guest));
        told.send(()).unwrap();
    });
    driven.connect();
    tells.recv_timeout(LONGEST_TEST_WAIT).unwrap();
    for _ in 0..2 {
        driven.now += 15_000;
        assert!(driven.carrier.turn(driven.now).is_empty());
    }
    driven.now += 14_999;
    assert!(driven.carrier.turn(driven.now).is_empty());
    driven.now += 1;
    let happened = driven.carrier.turn(driven.now);
    assert!(
        matches!(
            happened[..],
            [Happened::Cut {
                why: Cut::Silent,
                next_attempt_at: Some(_)
            }]
        ),
        "{happened:?}"
    );
}

#[test]
fn a_relay_that_takes_a_connection_and_says_nothing_is_given_up_after_ten_seconds() {
    let (told, tells) = channel();
    let mut guests = Vec::new();
    let mut driven = carrier_to_a_relay_that(move |guest| {
        told.send(guest.sock.peek(&mut [0]).unwrap()).unwrap();
        guests.push(guest);
    });
    driven.carrier.connect(driven.now);
    driven.now += 9_999;
    assert!(driven.carrier.turn(driven.now).is_empty());
    driven.now += 1;
    let (why, _) = driven.fails();
    assert!(matches!(why, Cut::NotAnswered), "{why:?}");
    assert_eq!(tells.recv_timeout(LONGEST_TEST_WAIT).unwrap(), 1);
}

#[test]
fn a_relay_that_is_not_there_is_not_reached() {
    let mut driven = carrier_to_nobody();
    driven.carrier.connect(driven.now);
    let (why, _) = driven.fails();
    assert!(matches!(why, Cut::NotReached(_)), "{why:?}");
}
