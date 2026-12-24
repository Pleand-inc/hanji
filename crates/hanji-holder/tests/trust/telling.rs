#![cfg(test)]

use hanji_protocol::trust::{
    AnswerToAnAct, DeviceIdentity, LogOfAccess, StandingOfARelay, TrustOnDisk,
};
use hanji_trust::{Act, GroupKind, Narrowing, Widening};

use crate::device::Device;
use crate::visited::InAnOrganisation;
use crate::world::World;

#[test]
fn an_app_gets_everything_when_it_connects() {
    let world = World::named("everything");
    let mut app = world.app();
    app.waits_for("everything", |told| {
        told.keys.is_some()
            && told.records.len() == 2
            && told.let_in.is_some()
            && told.is_open.is_some()
            && told.attached.is_some()
            && told.removals.is_some()
            && told.trust_on_disk == Some(TrustOnDisk::Saved)
            && told.log_of_access == Some(LogOfAccess::Written)
            && told.relays.len() == 2
    });
    assert!(
        app.told
            .relays
            .values()
            .all(|standing| *standing == StandingOfARelay::NotWanted)
    );
}

#[test]
fn every_app_gets_each_change() {
    let colleague = Device::named("지수의 맥", 110);
    let mut joined = InAnOrganisation::with("changes", &[&colleague]);
    let mut another = joined.world.app();
    let let_in = vec![DeviceIdentity(*colleague.id().bytes())];
    assert_eq!(
        joined
            .app
            .widens(&joined.person, Widening::LetIn(colleague.id())),
        AnswerToAnAct::Accepted
    );
    joined.app.turns_it_on(&joined.person);
    for app in [&mut another, &mut joined.app] {
        app.waits_for("the device on the list and an open computer", |told| {
            told.let_in.as_ref() == Some(&let_in) && told.is_open == Some(true)
        });
    }
    let takes_off = Act::Narrow(Narrowing::TakeOff(colleague.id()));
    assert_eq!(joined.app.does(&takes_off), AnswerToAnAct::Accepted);
    another.waits_for("an empty list", |told| {
        told.let_in.as_ref().is_some_and(Vec::is_empty)
    });
    another.waits_for_the_record(GroupKind::Organisation, |record| {
        record.group() == joined.record.group()
    });
}
