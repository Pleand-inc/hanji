#![cfg(test)]

use hanji_channel::{AttemptEnd, EndReason, Envelope};
use hanji_protocol::closing::Reason;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::trust::{AnswerToAnAct, DeviceIdentity, FromApp};
use hanji_trust::{Act, ActNumber, Narrowing, Widening};

use crate::app::App;
use crate::device::{Device, remove};
#[cfg(unix)]
use crate::plan::IS_HANDED_OVER;
use crate::visit::{Visit, asks};
use crate::visited::{InAnOrganisation, Visited};
use crate::world::{seconds, wait_until};

fn waits_for_the_attached(app: &mut App, devices: &[&Device]) {
    let mut attached = devices
        .iter()
        .map(|device| DeviceIdentity(*device.id().bytes()))
        .collect::<Vec<_>>();
    attached.sort_unstable();
    app.waits_for("the devices that are attached", |told| {
        told.attached.as_ref() == Some(&attached)
    });
}

fn is_attached(visited: &mut Visited, device: &Device) -> Visit {
    let mut visit = visited.is_asked_by(device).opened();
    visit.is_greeted(&mut visited.relay);
    visit
}

#[test]
fn turning_it_off_ends_every_channel() {
    let laptop = Device::named("집 맥북", 140);
    let mut visited = Visited::by_the_personal_group_of("turned-off", &[&laptop]);
    let mut visit = is_attached(&mut visited, &laptop);
    waits_for_the_attached(&mut visited.app, &[&laptop]);
    let turns_off = Act::Narrow(Narrowing::TurnOff);
    assert_eq!(visited.app.does(&turns_off), AnswerToAnAct::Accepted);
    assert_eq!(visit.end(&mut visited.relay), EndReason::TurnedOff);
    waits_for_the_attached(&mut visited.app, &[]);
    wait_until("a viewer that left", || {
        visited.world.text_of_the_log().contains("viewer-left")
    });
}

#[test]
fn a_person_ends_the_channel_of_one_device_and_the_other_one_goes_on() {
    let (laptop, tablet) = (Device::named("집 맥북", 141), Device::named("둘째 맥", 142));
    let mut visited = Visited::by_the_personal_group_of("cut-off", &[&laptop, &tablet]);
    let mut of_the_laptop = is_attached(&mut visited, &laptop);
    let mut of_the_tablet = is_attached(&mut visited, &tablet);
    waits_for_the_attached(&mut visited.app, &[&laptop, &tablet]);
    let ends = Act::Narrow(Narrowing::EndChannel(laptop.id()));
    assert_eq!(visited.app.does(&ends), AnswerToAnAct::Accepted);
    assert_eq!(
        of_the_laptop.end(&mut visited.relay),
        EndReason::EndedAtTheComputer
    );
    waits_for_the_attached(&mut visited.app, &[&tablet]);
    of_the_tablet.goes_on(&mut visited.relay);
    assert_eq!(of_the_tablet.ended, None);
}

#[test]
fn a_removal_ends_the_channel_of_the_device_and_refuses_the_next_one() {
    let (lost, laptop) = (Device::named("잃은 맥", 143), Device::named("집 맥북", 144));
    let mut visited = Visited::by_the_personal_group_of("removed", &[&lost, &laptop]);
    let mut visit = is_attached(&mut visited, &lost);
    let removal = laptop.states_elsewhere(visited.group, (remove(lost.id()), seconds()));
    visited.relay.gives(&[removal]);
    assert_eq!(visit.end(&mut visited.relay), EndReason::NotAMember);
    assert_eq!(
        visited.is_asked_by(&lost).refusal(),
        Some(AttemptEnd::NotAMember)
    );
}

#[test]
fn taking_a_device_off_the_list_ends_its_channel() {
    let jisu = Device::named("지수의 맥", 145);
    let mut joined = InAnOrganisation::with("taken-off", &[&jisu]);
    let lets_in = Widening::LetIn(jisu.id());
    assert_eq!(
        joined.app.widens(&joined.person, lets_in),
        AnswerToAnAct::Accepted
    );
    joined.app.turns_it_on(&joined.person);
    let group = joined.record.group();
    let mut relay = joined.world.relay.takes(group, joined.person.id());
    let way = (group, &joined.person.card);
    let mut visit = asks(&jisu, way, &mut relay).opened();
    let takes_off = Act::Narrow(Narrowing::TakeOff(jisu.id()));
    assert_eq!(joined.app.does(&takes_off), AnswerToAnAct::Accepted);
    assert_eq!(visit.end(&mut relay), EndReason::TakenOffTheList);
    let refusal = asks(&jisu, way, &mut relay).refusal();
    assert_eq!(refusal, Some(AttemptEnd::NotLetIn));
}

#[test]
fn an_act_that_comes_over_a_channel_is_malformed() {
    let laptop = Device::named("집 맥북", 146);
    let mut visited = Visited::by_the_personal_group_of("act-over-a-channel", &[&laptop]);
    let mut visit = is_attached(&mut visited, &laptop);
    let act = visited
        .person
        .widens(Widening::LetIn(laptop.id()), ActNumber::from_bytes([1; 16]));
    visit.writes(&FromApp::Act(act.to_bytes()).to_bytes().unwrap());
    visit.goes_on_until(
        &mut visited.relay,
        ("a closing", |visit| {
            visit.messages().iter().any(|message| {
                matches!(
                    message,
                    FromHolder::Closing(closing) if closing.reason == Reason::MessageMalformed
                )
            })
        }),
    );
    assert_eq!(visit.end(&mut visited.relay), EndReason::WindowLeft);
    assert_eq!(visited.app.told.let_in, Some(Vec::new()));
}

#[test]
fn a_channel_that_begins_with_a_request_for_a_number_is_closed_without_one() {
    let laptop = Device::named("집 맥북", 151);
    let mut visited = Visited::by_the_personal_group_of("number-over-a-channel", &[&laptop]);
    let mut visit = visited.is_asked_by(&laptop).opened();
    visit.writes(&FromApp::RequestForANumber.to_bytes().unwrap());
    assert_eq!(visit.end(&mut visited.relay), EndReason::WindowLeft);
    assert_eq!(visit.messages(), []);
}

#[test]
fn a_changed_frame_ends_its_channel_and_no_other_one() {
    let (laptop, tablet) = (Device::named("집 맥북", 152), Device::named("둘째 맥", 153));
    let mut visited = Visited::by_the_personal_group_of("changed-frame", &[&laptop, &tablet]);
    let mut of_the_laptop = is_attached(&mut visited, &laptop);
    let mut of_the_tablet = is_attached(&mut visited, &tablet);
    waits_for_the_attached(&mut visited.app, &[&laptop, &tablet]);
    of_the_laptop.sends_a_changed_frame(&visited.relay);
    waits_for_the_attached(&mut visited.app, &[&tablet]);
    of_the_tablet.goes_on(&mut visited.relay);
    assert_eq!(of_the_tablet.ended, None);
}

#[test]
fn a_viewer_that_ends_its_channel_is_attached_no_longer() {
    let laptop = Device::named("집 맥북", 147);
    let mut visited = Visited::by_the_personal_group_of("viewer-left", &[&laptop]);
    let mut visit = is_attached(&mut visited, &laptop);
    waits_for_the_attached(&mut visited.app, &[&laptop]);
    visit.channel.end(EndReason::WindowLeft);
    while !visit.channel.is_over() {
        visit.goes_on(&mut visited.relay);
    }
    waits_for_the_attached(&mut visited.app, &[]);
}

#[test]
fn a_device_that_the_relay_lost_is_attached_no_longer_and_opens_again() {
    let laptop = Device::named("집 맥북", 148);
    let mut visited = Visited::by_the_personal_group_of("not-connected", &[&laptop]);
    is_attached(&mut visited, &laptop);
    waits_for_the_attached(&mut visited.app, &[&laptop]);
    visited.relay.says(&Envelope::NotConnected(laptop.id()));
    waits_for_the_attached(&mut visited.app, &[]);
    is_attached(&mut visited, &laptop);
    waits_for_the_attached(&mut visited.app, &[&laptop]);
}

#[test]
fn a_cut_connection_comes_back_and_the_device_opens_again() {
    let laptop = Device::named("집 맥북", 149);
    let mut visited = Visited::by_the_personal_group_of("cut", &[&laptop]);
    is_attached(&mut visited, &laptop);
    waits_for_the_attached(&mut visited.app, &[&laptop]);
    visited
        .relay
        .closes_with("the relay is replaced by a new version");
    waits_for_the_attached(&mut visited.app, &[]);
    visited.relay = visited
        .world
        .relay
        .takes(visited.group, visited.person.id());
    is_attached(&mut visited, &laptop);
}

#[cfg(unix)]
#[test]
fn a_handover_ends_the_channels_so_that_they_open_again() {
    let laptop = Device::named("집 맥북", 150);
    let mut visited = Visited::by_the_personal_group_of("handed-over", &[&laptop]);
    let mut visit = is_attached(&mut visited, &laptop);
    visited.world.holds(IS_HANDED_OVER);
    let reason = visit.end(&mut visited.relay);
    assert_eq!(reason, EndReason::HandedOver);
    assert!(reason.opens_again());
}
