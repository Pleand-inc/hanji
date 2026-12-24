use std::io::Read;
use std::net::TcpListener;
use std::sync::mpsc::channel;
use std::time::Duration;

use hanji_holder::carrier::{Cut, trust_of_the_system};

use crate::certificates::certificates_for;
use crate::world::{
    Guest, answer_in_http, carrier_to, carrier_to_a_relay_that, for_a_moment, relay_with,
};

const LONGEST_TEST_WAIT: Duration = Duration::from_secs(20);

#[test]
fn a_certificate_that_the_system_does_not_trust_ends_the_attempt_before_a_byte_about_the_group() {
    let (told, tells) = channel();
    let port = relay_with(&certificates_for("localhost"), move |mut guest: Guest| {
        let mut bytes = [0; 4096];
        told.send(guest.read(&mut bytes).unwrap_or(0)).unwrap();
    });
    let mut driven = carrier_to(port, trust_of_the_system().unwrap());
    driven.carrier.connect(driven.now);
    let (why, _) = driven.fails();
    assert!(matches!(why, Cut::NotVerified(_)), "{why:?}");
    assert!(
        why.to_string()
            .starts_with("the relay could not be verified")
    );
    assert_eq!(tells.recv_timeout(LONGEST_TEST_WAIT).unwrap(), 0);
}

#[test]
fn a_trusted_certificate_for_another_name_ends_the_attempt() {
    let certificates = certificates_for("relay.example");
    let port = relay_with(&certificates, |mut guest: Guest| {
        let mut bytes = [0; 4096];
        assert!(!guest.read(&mut bytes).is_ok_and(|length| length > 0));
    });
    let mut driven = carrier_to(port, certificates.trust);
    driven.carrier.connect(driven.now);
    let (why, _) = driven.fails();
    assert!(matches!(why, Cut::NotVerified(_)), "{why:?}");
}

#[test]
fn a_redirect_is_not_followed() {
    let other = TcpListener::bind("127.0.0.1:0").unwrap();
    other.set_nonblocking(true).unwrap();
    let port = other.local_addr().unwrap().port();
    let mut driven = carrier_to_a_relay_that(move |guest| {
        answer_in_http(
            guest,
            &format!(
                "HTTP/1.1 302 Found\r\nlocation: https://localhost:{port}/group\r\ncontent-length: 0\r\n\r\n"
            ),
        );
    });
    driven.carrier.connect(driven.now);
    let (why, _) = driven.fails();
    assert!(matches!(why, Cut::NotAsExpected(_)), "{why:?}");
    assert!(
        why.to_string()
            .starts_with("the relay did not answer as expected")
    );
    for_a_moment();
    assert!(other.accept().is_err());
}
