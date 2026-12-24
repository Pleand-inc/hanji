#![cfg(test)]

use crate::world::{proof_after, takes_a_proof, two_computers};
use hanji_channel::MILLISECONDS_OF_AN_OPENING;

#[test]
fn a_request_that_is_repeated_each_second_does_not_hold_its_opening_past_ten_seconds() {
    let computers = two_computers();
    let mut openings = computers.openings();
    let (mut asking, request) = computers.asks(0);
    let known = computers.known(&request).unwrap();
    let mut answer = None;
    for now in (0..MILLISECONDS_OF_AN_OPENING).step_by(1_000) {
        answer = openings.take_a_request(&known, now);
        assert!(answer.is_some());
        assert_eq!(openings.count_of_unproven(), 1);
    }
    assert_eq!(openings.gives_one_up_at(), Some(MILLISECONDS_OF_AN_OPENING));
    openings.tick(MILLISECONDS_OF_AN_OPENING);
    assert_eq!(openings.count_of_unproven(), 0);

    let proof = proof_after(&mut asking, &answer.unwrap(), &computers.laptop).unwrap();
    assert!(takes_a_proof(&mut openings, &proof, MILLISECONDS_OF_AN_OPENING).is_none());
}
