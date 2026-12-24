#![cfg(test)]

use crate::pairing::{Pairing, code};
use crate::world::{Device, LATER, START};
use hanji_trust::{Approval, Body, Record, Removal};

const FOUR_MINUTES: u64 = 240_000;
const BYTES_OF_A_LARGE_RECORD: usize = 100 * 1_024;
const DEVICES_THAT_CAME_AND_WENT: u8 = 200;

fn a_large_record_of(member: &Device) -> Record {
    let mut record = member.founds_a_personal_group();
    let states = member.states(record.group());
    let mut statements = Vec::new();
    for number in 1..=DEVICES_THAT_CAME_AND_WENT {
        let device = Device::new(50 + number, &"맥".repeat(64));
        let approved_at = START + 2 * u64::from(number);
        let approval = Body::Approve(Approval {
            card: device.card.clone(),
            administrator: false,
        });
        let removal = Body::Remove(Removal {
            device: device.id(),
            kept: Vec::new(),
        });
        statements.push(states(approved_at, approval));
        statements.push(states(approved_at + 1, removal));
    }
    record.take(statements);
    assert!(record.to_bytes().len() > BYTES_OF_A_LARGE_RECORD);
    record
}

fn passes_at(pairing: &mut Pairing, now: u64) {
    loop {
        if let Some(bytes) = pairing.to_the_approving.pop_front() {
            let events = pairing.approving.receive(&bytes, now);
            pairing.note_at_the_approving(events);
        } else if let Some(bytes) = pairing.to_the_joining.pop_front() {
            let events = pairing.joining.receive(&bytes, LATER);
            pairing.note_at_the_joining(events);
        } else {
            return;
        }
    }
}

#[test]
fn a_device_that_waited_four_minutes_joins_with_a_record_of_more_than_100_kib() {
    let (member, new) = (Device::new(1, "맥 미니"), Device::new(2, "집 맥북"));
    let record = a_large_record_of(&member);
    let mut pairing = Pairing::with_codes((member, new, record), code(), &code());
    pairing.pass();
    assert_eq!(pairing.approving.tick(FOUR_MINUTES), []);
    assert!(pairing.approving.may_be_approved(FOUR_MINUTES));
    pairing.approve();
    passes_at(&mut pairing, FOUR_MINUTES);
    let [invitation] = pairing.asked_at_the_joining.as_slice() else {
        panic!("the person at the new device is asked once");
    };
    assert_eq!(invitation.record.to_bytes(), pairing.record.to_bytes());
    assert!(invitation.record.admits(pairing.new.id(), LATER));
    pairing.join();
    passes_at(&mut pairing, FOUR_MINUTES);
    assert!(pairing.has_joined);
    assert!(pairing.approving.is_over() && pairing.joining.is_over());
    assert_eq!(
        (pairing.end_at_the_approving, pairing.end_at_the_joining),
        (None, None)
    );
}
