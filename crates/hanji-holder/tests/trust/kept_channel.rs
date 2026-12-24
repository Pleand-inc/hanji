#![cfg(test)]

use hanji_channel::{Allowance, Envelope};
use hanji_holder::carrier::now;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{Numbering, RequestNumber, TerminalNumber};
use hanji_protocol::trust::DeviceIdentity;
use hanji_protocol::viewer::{FromViewer, ReadHistory};

use crate::app::App;
use crate::device::Device;
use crate::relay_of_a_test::Guest;
use crate::visit::Visit;

const TERMINAL_THAT_NOBODY_OPENED: TerminalNumber = TerminalNumber(u64::MAX);
const MILLISECONDS_AFTER_WHICH_EVERYTHING_IS_ACKNOWLEDGED: u64 = 500;

fn count_of_the_answers(visit: &Visit) -> usize {
    visit
        .messages()
        .iter()
        .filter(|message| matches!(message, FromHolder::Answer(_)))
        .count()
}

pub fn is_answered(visit: &mut Visit, relay: &mut Guest) {
    let before = count_of_the_answers(visit);
    let request = FromViewer::ReadHistory(ReadHistory {
        request: RequestNumber(1),
        terminal: TERMINAL_THAT_NOBODY_OPENED,
        numbering: Numbering(0),
        first_row: 0,
        count: 1,
    });
    visit.writes(&request.to_bytes().unwrap());
    visit.goes_on_until(
        relay,
        ("an answer over the channel", |visit| {
            count_of_the_answers(visit) > before
        }),
    );
    assert_eq!(visit.ended, None);
}

pub fn acknowledges_everything(visit: &mut Visit, relay: &Guest) {
    let then = now() + MILLISECONDS_AFTER_WHICH_EVERYTHING_IS_ACKNOWLEDGED;
    while let Some(frame) = visit
        .channel
        .next_frame(Allowance::EveryFrame, then)
        .unwrap()
    {
        relay.says(&Envelope::FromAMember(visit.device, frame));
    }
}

pub fn identities_of(devices: &[&Device]) -> Vec<DeviceIdentity> {
    let mut identities = devices
        .iter()
        .map(|device| DeviceIdentity(*device.id().bytes()))
        .collect::<Vec<_>>();
    identities.sort_unstable();
    identities
}

pub fn waits_for_the_attached(app: &mut App, devices: &[&Device]) {
    let attached = identities_of(devices);
    app.waits_for("the devices that are attached", |told| {
        told.attached.as_ref() == Some(&attached)
    });
}

pub fn are_attached_now(app: &mut App, devices: &[&Device]) {
    app.number();
    assert_eq!(app.told.attached, Some(identities_of(devices)));
}
