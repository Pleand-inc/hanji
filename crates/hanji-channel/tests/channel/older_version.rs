#![cfg(test)]

use std::ops::Range;

use crate::world::two_computers;
use hanji_channel::VERSION;
use hanji_trust::{Purpose, text_for};
use snow::Builder;

const PLACE_OF_THE_VERSION: Range<usize> = 17..19;
const PLACE_OF_THE_CALL: Range<usize> = 1..115;

#[test]
fn a_holder_of_an_older_version_does_not_take_a_request_whose_version_was_replaced_by_its_own() {
    let computers = two_computers();
    let (_, unchanged) = computers.asks(0);
    let mut replaced = unchanged.clone();
    replaced[PLACE_OF_THE_VERSION].copy_from_slice(&(VERSION - 1).to_be_bytes());
    let secret = computers.office.secret();
    let key_of_the_other = computers.laptop.card.keys().channel();

    let taken = [&unchanged, &replaced].map(|request| {
        let bound_to = text_for(Purpose::HandshakeOfAChannel, &request[PLACE_OF_THE_CALL]);
        let mut handshake = Builder::new("Noise_KK_25519_ChaChaPoly_SHA256".parse().unwrap())
            .local_private_key(secret.bytes())
            .unwrap()
            .remote_public_key(key_of_the_other.bytes())
            .unwrap()
            .prologue(&bound_to)
            .unwrap()
            .build_responder()
            .unwrap();
        let mut payload = [0; 1_024];
        handshake
            .read_message(&request[PLACE_OF_THE_CALL.end..], &mut payload)
            .is_ok()
    });
    assert_eq!(taken, [true, false]);
}
