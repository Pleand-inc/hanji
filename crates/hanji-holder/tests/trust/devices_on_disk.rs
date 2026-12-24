#![cfg(test)]

use std::time::Duration;

use hanji_channel::{AttemptEnd, EndReason};
use hanji_protocol::trust::{ActRefusal, AnswerToAnAct, TrustOnDisk};
use hanji_trust::{Act, Narrowing, Widening};

use crate::device::Device;
use crate::kept_channel::identities_of;
use crate::plan::TRUST_FINDS_NO_ROOM;
use crate::relay_of_a_test::Guest;
use crate::visit::{Asked, asks};
use crate::visited::InAnOrganisation;

fn open_with(name: &str, colleague: &Device) -> (InAnOrganisation, Guest) {
    let mut joined = InAnOrganisation::with(name, &[colleague]);
    joined.app.turns_it_on(&joined.person);
    let relay = relay_of(&joined);
    (joined, relay)
}

fn relay_of(joined: &InAnOrganisation) -> Guest {
    let group = joined.record.group();
    joined.world.relay.takes(group, joined.person.id())
}

fn asked_by(device: &Device, joined: &InAnOrganisation, relay: &mut Guest) -> Asked {
    asks(device, (joined.record.group(), &joined.person.card), relay)
}

fn lets_in(joined: &mut InAnOrganisation, device: &Device) -> AnswerToAnAct {
    let widening = Widening::LetIn(device.id());
    joined.app.widens(&joined.person, widening)
}

fn takes_off(joined: &mut InAnOrganisation, device: &Device) -> AnswerToAnAct {
    let act = Act::Narrow(Narrowing::TakeOff(device.id()));
    joined.app.does(&act)
}

#[test]
fn a_device_that_is_let_in_while_the_disk_is_full_gets_no_channel() {
    let jisu = Device::named("지수의 맥", 161);
    let (mut joined, mut relay) = open_with("let-in-full", &jisu);
    joined.world.holds(TRUST_FINDS_NO_ROOM);
    assert_eq!(
        lets_in(&mut joined, &jisu),
        AnswerToAnAct::Refused(ActRefusal::NotSaved)
    );
    let refusal = asked_by(&jisu, &joined, &mut relay).refusal();
    assert_eq!(refusal, Some(AttemptEnd::NotLetIn));
}

#[test]
fn a_device_that_is_taken_off_while_the_disk_is_full_loses_its_channel_and_stays_off() {
    let jisu = Device::named("지수의 맥", 162);
    let (mut joined, mut relay) = open_with("taken-off-full", &jisu);
    assert_eq!(lets_in(&mut joined, &jisu), AnswerToAnAct::Accepted);
    let mut visit = asked_by(&jisu, &joined, &mut relay).opened();
    joined.world.holds(TRUST_FINDS_NO_ROOM);
    assert_eq!(
        takes_off(&mut joined, &jisu),
        AnswerToAnAct::AcceptedAndNotSaved
    );
    assert_eq!(visit.end(&mut relay), EndReason::TakenOffTheList);
    let refusal = asked_by(&jisu, &joined, &mut relay).refusal();
    assert_eq!(refusal, Some(AttemptEnd::NotLetIn));
    joined.app.waits_for("trust that is not saved", |told| {
        told.trust_on_disk == Some(TrustOnDisk::NotSaved)
    });
    joined.world.holds_no_longer(TRUST_FINDS_NO_ROOM);
    joined.world.time_passes(Duration::from_secs(10));
    joined.app.waits_for("trust that is saved", |told| {
        told.trust_on_disk == Some(TrustOnDisk::Saved)
    });
    joined.world.kill();
    joined.world.start();
    let mut relay = relay_of(&joined);
    let refusal = asked_by(&jisu, &joined, &mut relay).refusal();
    assert_eq!(refusal, Some(AttemptEnd::NotLetIn));
}

#[test]
fn the_next_holder_lets_a_device_in_whose_removal_never_reached_the_disk() {
    let jisu = Device::named("지수의 맥", 164);
    let (mut joined, mut relay) = open_with("taken-off-not-saved", &jisu);
    assert_eq!(lets_in(&mut joined, &jisu), AnswerToAnAct::Accepted);
    joined.world.holds(TRUST_FINDS_NO_ROOM);
    assert_eq!(
        takes_off(&mut joined, &jisu),
        AnswerToAnAct::AcceptedAndNotSaved
    );
    let refusal = asked_by(&jisu, &joined, &mut relay).refusal();
    assert_eq!(refusal, Some(AttemptEnd::NotLetIn));
    joined.world.kill();
    joined.world.start();
    let mut app = joined.world.app();
    app.waits_for("the list of the next holder", |told| {
        told.let_in == Some(identities_of(&[&jisu]))
    });
    let mut relay = relay_of(&joined);
    asked_by(&jisu, &joined, &mut relay).opened();
}

#[test]
fn the_next_holder_refuses_a_device_that_was_taken_off_just_before_a_kill() {
    let jisu = Device::named("지수의 맥", 163);
    let (mut joined, mut relay) = open_with("taken-off-killed", &jisu);
    assert_eq!(lets_in(&mut joined, &jisu), AnswerToAnAct::Accepted);
    asked_by(&jisu, &joined, &mut relay).opened();
    assert_eq!(takes_off(&mut joined, &jisu), AnswerToAnAct::Accepted);
    joined.world.kill();
    joined.world.start();
    let mut relay = relay_of(&joined);
    let refusal = asked_by(&jisu, &joined, &mut relay).refusal();
    assert_eq!(refusal, Some(AttemptEnd::NotLetIn));
}
