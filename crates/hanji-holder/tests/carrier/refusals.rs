use hanji_holder::carrier::{Cut, HEADER_OF_A_REFUSAL, Refusal};

use crate::world::{answer_in_http, carrier_to_a_relay_that, close_with, welcome};

#[test]
fn each_reason_that_closes_a_connection_is_told_and_the_attempts_go_on() {
    let mut reasons = Refusal::ALL.into_iter();
    let mut driven = carrier_to_a_relay_that(move |guest| {
        if let Some(reason) = reasons.next() {
            close_with(welcome(guest), reason.words());
        }
    });
    driven.carrier.connect(driven.now);
    for expected in Refusal::ALL {
        let (why, wait) = driven.fails();
        assert!(
            matches!(why, Cut::Refused(refusal) if refusal == expected),
            "{why:?}"
        );
        assert!(wait >= 500);
        driven.wait_for_the_next_attempt();
    }
    driven.fails();
}

#[test]
fn a_group_that_is_listed_later_is_connected_without_an_act_of_a_person() {
    let mut refused = 0;
    let mut hosts = Vec::new();
    let mut driven = carrier_to_a_relay_that(move |guest| {
        if refused == 8 {
            hosts.push(welcome(guest));
        } else {
            refused += 1;
            let words = Refusal::GroupNotAdmitted.words();
            answer_in_http(
                guest,
                &format!(
                    "HTTP/1.1 403 Forbidden\r\n{HEADER_OF_A_REFUSAL}: {words}\r\ncontent-length: 0\r\n\r\n"
                ),
            );
        }
    });
    driven.carrier.connect(driven.now);
    for _ in 0..8 {
        let (why, wait) = driven.fails();
        assert!(
            matches!(why, Cut::Refused(Refusal::GroupNotAdmitted)),
            "{why:?}"
        );
        assert!(wait <= 60_000);
        driven.wait_for_the_next_attempt();
    }
    driven.is_connected_next();
}

#[test]
fn a_device_that_was_replaced_connects_again_only_when_its_person_asks() {
    let mut driven = carrier_to_a_relay_that(|guest| close_with(welcome(guest), "replaced"));
    driven.carrier.connect(driven.now);
    let (why, next_attempt_at) = driven.cut();
    assert!(matches!(why, Cut::Replaced), "{why:?}");
    assert_eq!(next_attempt_at, None);
    assert_eq!(driven.carrier.wakes_at(), None);
    let much_later = driven.now + 3_600_000;
    assert!(driven.carrier.turn(much_later).is_empty());
    assert!(driven.carrier.the_computer_woke(much_later).is_empty());
    assert!(driven.carrier.the_network_changed(much_later).is_empty());
    assert_eq!(driven.carrier.connect(much_later).len(), 1);
    let (why, _) = driven.cut();
    assert!(matches!(why, Cut::Replaced), "{why:?}");
}
