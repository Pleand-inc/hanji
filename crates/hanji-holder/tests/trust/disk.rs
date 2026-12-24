#![cfg(test)]

use std::time::{Duration, Instant};

use hanji_channel::EndReason;
use hanji_protocol::trust::{ActRefusal, AnswerToAnAct, TrustOnDisk};
use hanji_trust::{Act, GroupKind, Narrowing, Widening};

use crate::device::Device;
use crate::plan::{TRUST_DOES_NOT_RETURN, TRUST_FINDS_NO_ROOM};
use crate::visited::Visited;
use crate::world::World;

const WAIT_FOR_A_WRITE: Duration = Duration::from_secs(1);
const LONGEST_WAIT_FOR_THE_ANSWER: Duration = Duration::from_secs(4);

#[test]
fn turning_it_off_ends_the_channels_although_the_write_does_not_return() {
    let laptop = Device::named("집 맥북", 190);
    let mut visited = Visited::by_the_personal_group_of("held-narrowing", &[&laptop]);
    let mut visit = visited.is_asked_by(&laptop).opened();
    visited.world.holds(TRUST_DOES_NOT_RETURN);
    let began = Instant::now();
    assert_eq!(
        visited.app.does(&Act::Narrow(Narrowing::TurnOff)),
        AnswerToAnAct::AcceptedAndNotSaved
    );
    let waited = began.elapsed();
    assert!(waited >= WAIT_FOR_A_WRITE, "{waited:?}");
    assert!(waited < LONGEST_WAIT_FOR_THE_ANSWER, "{waited:?}");
    assert_eq!(visit.end(&mut visited.relay), EndReason::TurnedOff);
    assert_eq!(visited.is_asked_by(&laptop).refusal(), None);
    visited.world.holds_no_longer(TRUST_DOES_NOT_RETURN);
}

#[test]
fn an_accepted_act_is_there_after_the_holder_was_killed() {
    let mut world = World::named("killed");
    let mut app = world.app();
    let person = app.sets_up();
    let group = app.founds(&person, GroupKind::Personal);
    app.turns_it_on(&person);
    world.kill();
    world.start();
    let mut app = world.app();
    app.waits_for("an open computer", |told| told.is_open == Some(true));
    app.waits_for_the_record(GroupKind::Personal, |record| record.group() == group);
}

#[test]
fn an_act_that_gives_trust_is_refused_while_the_disk_takes_nothing() {
    let world = World::named("full-widening");
    let mut app = world.app();
    let person = app.sets_up();
    world.holds(TRUST_FINDS_NO_ROOM);
    assert_eq!(
        app.widens(&person, Widening::TurnOn),
        AnswerToAnAct::Refused(ActRefusal::NotSaved)
    );
    assert_eq!(app.told.is_open, Some(false));
}

#[test]
fn an_act_that_takes_trust_away_holds_while_the_disk_takes_nothing() {
    let mut world = World::named("full-narrowing");
    let mut app = world.app();
    let person = app.sets_up();
    app.turns_it_on(&person);
    world.holds(TRUST_FINDS_NO_ROOM);
    assert_eq!(
        app.does(&Act::Narrow(Narrowing::TurnOff)),
        AnswerToAnAct::AcceptedAndNotSaved
    );
    app.waits_for("a closed computer whose trust is not saved", |told| {
        told.is_open == Some(false) && told.trust_on_disk == Some(TrustOnDisk::NotSaved)
    });
    world.holds_no_longer(TRUST_FINDS_NO_ROOM);
    world.time_passes(Duration::from_secs(10));
    app.waits_for("trust that is saved", |told| {
        told.trust_on_disk == Some(TrustOnDisk::Saved)
    });
    world.kill();
    world.start();
    let mut app = world.app();
    app.person_of_the_computer();
    app.number();
    assert_eq!(app.told.is_open, Some(false));
}
