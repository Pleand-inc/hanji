#![cfg(test)]

use std::time::Duration;

use hanji_protocol::trust::{AnswerToAnAct, FromApp, Pairing};
use hanji_trust::{Act, Narrowing};

use crate::device::Device;
use crate::visited::Visited;

const REFUSED: &str = "channel-refused";

#[test]
fn the_log_of_access_names_each_event_with_its_device() {
    let laptop = Device::named("집 맥북", 160);
    let mut visited = Visited::by_the_personal_group_of("access", &[&laptop]);
    let mut visit = visited.is_asked_by(&laptop).opened();
    visited.app.sends(&FromApp::Pairing(Pairing::Started));
    let turns_off = Act::Narrow(Narrowing::TurnOff);
    assert_eq!(visited.app.does(&turns_off), AnswerToAnAct::Accepted);
    visit.end(&mut visited.relay);
    let ended = visited
        .world
        .waits_for_the_access_log("the end of a channel", |line| line.event == "channel-ended");
    assert_eq!(ended.name.as_deref(), Some("집 맥북"));
    let events = visited
        .world
        .access_log()
        .into_iter()
        .map(|line| line.event)
        .collect::<Vec<_>>();
    assert_eq!(
        events,
        [
            "keys-made",
            "group-founded",
            "device-approved",
            "opened-to-other-devices",
            "channel-opened",
            "pairing-started",
            "closed-to-other-devices",
            "channel-ended",
        ]
    );
}

#[test]
fn repeated_refusals_of_strangers_are_one_line_of_an_hour() {
    let mut visited = Visited::by_the_personal_group_of("strangers", &[]);
    for number in [161, 162] {
        let stranger = Device::named("낯선 맥", number);
        assert_eq!(visited.is_asked_by(&stranger).refusal(), None);
    }
    visited.world.time_passes(Duration::from_hours(1));
    let refused = visited
        .world
        .waits_for_the_access_log("the refusals", |line| line.event == REFUSED);
    assert_eq!(refused.count, 2);
    assert_eq!(refused.name, None);
    assert!(refused.unknown.is_some());
}
