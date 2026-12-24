use std::sync::mpsc::channel;
use std::time::Duration;

use hanji_channel::MOST_BYTES_OF_AN_ENVELOPE;
use hanji_holder::carrier::{Cut, Happened, NotSent};
use tungstenite::Message;

use crate::world::{Host, carrier_to_a_relay_that, carrier_to_nobody, close_with, welcome};

const FRAMES_THAT_FILL_A_LINE: u16 = 2_000;
const LONGEST_TEST_WAIT: Duration = Duration::from_secs(20);

fn send(host: &mut Host, frame: Vec<u8>) {
    host.send(Message::Binary(frame.into())).unwrap();
}

fn numbered(number: u16) -> Vec<u8> {
    let mut frame = vec![0xff; 60_000];
    frame[..2].copy_from_slice(&number.to_be_bytes());
    frame
}

#[test]
fn frames_of_any_bytes_pass_in_both_directions_as_they_are() {
    let mut driven = carrier_to_a_relay_that(|guest| {
        let mut host = welcome(guest);
        while let Ok(message) = host.read() {
            if message.is_binary() {
                host.send(message).unwrap();
            }
        }
    });
    driven.connect();
    let longest = (0..=255).cycle().take(MOST_BYTES_OF_AN_ENVELOPE).collect();
    for frame in [Vec::new(), vec![0], longest] {
        driven.carrier.send(frame.clone()).unwrap();
        assert_eq!(driven.frames(1), [frame]);
    }
}

#[test]
fn a_frame_that_is_longer_than_a_relay_passes_ends_the_connection() {
    let mut driven = carrier_to_a_relay_that(|guest| {
        let mut host = welcome(guest);
        send(&mut host, vec![0; MOST_BYTES_OF_AN_ENVELOPE + 1]);
        crate::world::read_to_the_end(&mut host);
    });
    driven.carrier.connect(driven.now);
    let (why, _) = driven.fails();
    assert!(matches!(why, Cut::Broken(_)), "{why:?}");
}

#[test]
fn each_frame_that_came_before_a_close_is_given_in_order_before_the_cut() {
    let mut driven = carrier_to_a_relay_that(|guest| {
        let mut host = welcome(guest);
        for number in 0..100 {
            send(&mut host, vec![number]);
        }
        close_with(host, "");
    });
    driven.carrier.connect(driven.now);
    let mut frames = Vec::new();
    let mut is_cut = false;
    while !is_cut {
        for happened in driven.next() {
            assert!(!is_cut);
            match happened {
                Happened::Came(frame) => frames.push(frame),
                Happened::Cut { .. } => is_cut = true,
                Happened::AttemptBegan | Happened::Connected | Happened::Said(_) => {}
            }
        }
    }
    let expected = (0..100).map(|number| vec![number]).collect::<Vec<_>>();
    assert_eq!(frames, expected);
}

#[test]
fn a_relay_that_reads_nothing_fills_a_bounded_place_and_still_is_heard() {
    let (goes_on, waits) = channel::<()>();
    let (told, tells) = channel();
    let mut driven = carrier_to_a_relay_that(move |guest| {
        let mut host = welcome(guest);
        waits.recv().unwrap();
        send(&mut host, vec![7]);
        waits.recv().unwrap();
        for message in std::iter::from_fn(|| host.read().ok()) {
            if message.is_binary() {
                told.send(message.into_data().to_vec()).unwrap();
            }
        }
    });
    driven.connect();
    let mut sent = 0;
    let refusal = loop {
        assert!(sent < FRAMES_THAT_FILL_A_LINE);
        match driven.carrier.send(numbered(sent)) {
            Ok(()) => sent += 1,
            Err(refusal) => break refusal,
        }
    };
    assert_eq!(refusal, NotSent::NoRoom);
    assert!(driven.carrier.waits_for_room());
    goes_on.send(()).unwrap();
    assert_eq!(driven.frames(1), [[7]]);
    assert!(driven.carrier.waits_for_room());
    goes_on.send(()).unwrap();
    while driven.carrier.waits_for_room() {
        assert!(driven.carrier.turn(driven.now).is_empty());
        std::thread::yield_now();
    }
    for number in 0..sent {
        let frame = tells.recv_timeout(LONGEST_TEST_WAIT).unwrap();
        assert!(frame == numbered(number), "frame {number}");
    }
}

#[test]
fn what_the_relay_says_in_words_is_told_apart_from_a_frame() {
    let mut hosts = Vec::new();
    let mut driven = carrier_to_a_relay_that(move |guest| {
        let mut host = welcome(guest);
        host.send(Message::Text("other end entered".into()))
            .unwrap();
        hosts.push(host);
    });
    driven.carrier.connect(driven.now);
    let mut happened = Vec::new();
    while happened.len() < 2 {
        happened.extend(driven.next());
    }
    assert!(
        matches!(&happened[..], [Happened::Connected, Happened::Said(words)] if words == "other end entered"),
        "{happened:?}"
    );
}

#[test]
fn a_device_without_a_connection_sends_nothing() {
    let mut driven = carrier_to_nobody();
    assert_eq!(driven.carrier.send(vec![1]), Err(NotSent::NotConnected));
}
