#![cfg(test)]

use std::time::Duration;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::closing::{Reason, SpokenByTheHolder};
use hanji_protocol::first::FirstMessage;
use hanji_protocol::numbers::RequestNumber;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::versions::Versions;
use hanji_protocol::viewer::{FromViewer, Secret, Session};

use crate::ending::opens_with_a_session;
use crate::newer::{lies_ready_and_acts, steps_in_the_log};
use crate::viewer::{Viewer, first_message};
use crate::world::World;

const THREE_TO_FOUR: Versions = Versions {
    lowest: 3,
    highest: 4,
};

fn world_that_speaks_three_to_four(name: &str) -> World {
    let mut world = World::planned(name);
    world.plan.lowest_version = THREE_TO_FOUR.lowest;
    world.plan.highest_version = THREE_TO_FOUR.highest;
    world.start();
    world
}

fn versions(lowest: u16, highest: u16) -> Versions {
    Versions { lowest, highest }
}

#[test]
fn the_holder_answers_with_the_highest_version_that_both_speak() {
    let world = world_that_speaks_three_to_four("common");
    let mut viewer = Viewer::that_speaks(world.connection(), versions(2, 3));
    viewer.until("the first answer", |viewer| viewer.greeting.is_some());
    let greeting = viewer.greeting.clone().unwrap();
    assert_eq!(greeting.agreed_version, 3);
    assert_eq!(greeting.version_of_the_holder, env!("CARGO_PKG_VERSION"));
    let mut other = Viewer::that_speaks(world.connection(), versions(3, 4));
    other.until("the first answer", |viewer| viewer.greeting.is_some());
    let number = other.greeting.unwrap().number_of_the_holder;
    assert_eq!(greeting.number_of_the_holder, number);
    let agent = viewer.opens_lines("exec cat").agent;
    viewer.shows(&[agent]);
    viewer.types(agent, "both ways");
    viewer.until_it_shows(agent, "both ways");
}

#[test]
fn a_viewer_without_a_common_version_is_told_what_the_holder_speaks() {
    let world = world_that_speaks_three_to_four("not-common");
    let mut other = Viewer::that_speaks(world.connection(), versions(3, 3));
    let mut viewer = Viewer::that_speaks(world.connection(), versions(2, 2));
    assert_eq!(
        viewer.until_it_is_closed(),
        Some(Reason::VersionNotCommon(SpokenByTheHolder {
            versions: THREE_TO_FOUR,
            version_of_the_holder: env!("CARGO_PKG_VERSION").to_owned(),
        }))
    );
    other.ping();
}

#[test]
fn a_request_for_a_handover_needs_no_common_version() {
    let world = world_that_speaks_three_to_four("take-over");
    let first = FirstMessage {
        versions: versions(2, 2),
        ..first_message(Purpose::TakeOver)
    };
    let mut asker = Viewer::that_begins_with(world.connection(), &first);
    assert_eq!(asker.until_it_is_closed(), Some(Reason::NewVersionMissing));
}

#[test]
fn each_purpose_gets_what_it_is_there_for() {
    let world = World::named("purposes");
    world.viewer().ping();
    let outcome = world.reporter().ask(|request| {
        FromViewer::Session(Session {
            request,
            secret: Secret::new("no secret of an agent".to_owned()),
            session: "s1".to_owned(),
            prompt: None,
        })
    });
    assert_eq!(outcome, Outcome::Refused(Refusal::SessionRefused));
    let mut asker = Viewer::over(world.connection(), Purpose::TakeOver);
    assert_eq!(asker.until_it_is_closed(), Some(Reason::NewVersionMissing));
}

#[test]
fn the_next_holder_has_another_number() {
    let mut world = World::named("numbers");
    let number_of = |world: &World| world.viewer().greeting.unwrap().number_of_the_holder;
    let first = number_of(&world);
    assert_eq!(number_of(&world), first);
    world.start_again();
    assert_ne!(number_of(&world), first);
}

#[test]
fn bytes_that_do_not_name_hanji_get_no_byte() {
    let world = World::named("not-hanji");
    let mut stranger = Viewer::silent_over(world.connection());
    stranger.send_bytes(b"GET / HTTP/1.1\r\n\r\n");
    assert_eq!(stranger.until_it_is_closed(), None);
    assert_eq!(stranger.got, []);
}

#[test]
fn a_form_that_another_program_writes_closes_no_tab() {
    let world = World::named("form");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat").number;
    let mut stranger = Viewer::silent_over(world.connection());
    stranger.send_bytes(format!("(close-tab {})", tab.0).as_bytes());
    assert_eq!(stranger.until_it_is_closed(), None);
    assert_eq!(stranger.got, []);
    viewer.ping();
    let left: Vec<_> = viewer.tabs.iter().map(|held| held.number).collect();
    assert_eq!(left, [tab]);
}

#[test]
fn a_first_message_that_does_not_come_within_ten_seconds_closes_the_connection() {
    let mut world = World::named("no-first");
    let mut silent = Viewer::silent_over(world.connection());
    let mut slow = Viewer::silent_over(world.connection());
    let first = first_message(Purpose::Attach).to_bytes().unwrap();
    for byte in &first[..9] {
        slow.send_bytes(&[*byte]);
        world.time_passes(Duration::from_secs(1));
        world.viewer().ping();
    }
    world.time_passes(Duration::from_secs(1));
    for connection in [&mut silent, &mut slow] {
        assert_eq!(connection.until_it_is_closed(), None);
        assert_eq!(connection.got, []);
    }
}

#[test]
fn a_device_can_attach_and_neither_take_over_nor_report() {
    let world = World::named("device");
    let (mut viewer, tab) = opens_with_a_session(&world, "read line; exit 1");
    let tried = world.path("tried");
    lies_ready_and_acts(&world, &format!("echo tried > {tried}"), ":");
    let another_session = FromViewer::Session(Session {
        request: RequestNumber(1),
        secret: Secret::new(world.file("secret-0").trim().to_owned()),
        session: "s2".to_owned(),
        prompt: None,
    });
    for (purpose, more) in [
        (Purpose::TakeOver, Vec::new()),
        (Purpose::Report, another_session.to_bytes().unwrap()),
    ] {
        let first = first_message(purpose).to_bytes().unwrap();
        let mut device = Viewer::silent_over(world.channel());
        device.send_bytes(&[first, more].concat());
        assert_eq!(
            device.until_it_is_closed(),
            Some(Reason::OnlyOnThisComputer)
        );
    }
    world.device().ping();
    assert_eq!(steps_in_the_log(&world), []);
    assert_eq!(world.file("tried"), "");
    viewer.types(tab.agent, "\n");
    viewer.until_it_ended(tab.agent);
    viewer.shows(&[tab.agent]);
    assert_eq!(viewer.starts(tab.agent), Outcome::Accepted);
    viewer.until_it_shows(tab.agent, "resumed s1");
}
