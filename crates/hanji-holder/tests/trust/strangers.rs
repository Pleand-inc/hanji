#![cfg(test)]

use std::io::{ErrorKind, Read, Write};

use hanji_channel::EndReason;
use hanji_protocol::closing::Reason;
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::trust::{AnswerToAnAct, FromApp, ToApp};
use hanji_trust::{Act, ActNumber, Narrowing, Widening};

use crate::device::Device;
use crate::memory_of_a_process::{grew_by_less_than_a_gibibyte, kilobytes_of};
use crate::trusted::trusted_by_the_holder_of;
#[cfg(unix)]
use crate::visit::first_message;
use crate::visited::Visited;
use crate::way::Way;
use crate::window::Window;
use crate::world::{PATIENCE, World};

const BYTES_OF_THE_LENGTH: usize = 4;

fn turns_off() -> Vec<u8> {
    FromApp::Act(Act::Narrow(Narrowing::TurnOff).to_bytes())
        .to_bytes()
        .unwrap()
}

fn with_its_length(body: &[u8]) -> Vec<u8> {
    let length = u32::try_from(body.len()).unwrap().to_le_bytes();
    [&length, body].concat()
}

fn bytes_until_it_is_closed(mut stream: Way, sent: &[u8]) -> Vec<u8> {
    stream.write_all(sent).unwrap_or_default();
    let mut came = Vec::new();
    if let Err(cause) = stream.read_to_end(&mut came) {
        assert_ne!(cause.kind(), ErrorKind::WouldBlock, "it was not closed");
    }
    came
}

fn answers_an_act_or_gives_a_number(came: &[u8]) -> bool {
    let mut rest = came;
    while let Some((message, after)) = message_at_the_start(rest).unwrap() {
        let message = ToApp::read(message).unwrap();
        if matches!(message, ToApp::NumberForAnAct(_) | ToApp::AnswerToAnAct(_)) {
            return true;
        }
        rest = after;
    }
    false
}

#[cfg(unix)]
#[test]
fn a_process_of_another_user_gets_no_byte_from_either_socket_and_changes_nothing() {
    let mut world = World::named("another-user");
    let mut app = world.app();
    let person = app.sets_up();
    app.turns_it_on(&person);
    let before = trusted_by_the_holder_of(&world);
    world.plan.user += 1;
    world.start_again();
    for (door, sent) in [
        (world.door_for_viewers(), first_message()),
        (world.door_for_acts(), turns_off()),
        (
            world.door_for_acts(),
            FromApp::RequestForANumber.to_bytes().unwrap(),
        ),
    ] {
        let stream = Way::to(&door, PATIENCE);
        assert_eq!(bytes_until_it_is_closed(stream, &sent), b"");
    }
    assert!(!world.text_of_the_log().contains("viewer-attached"));
    world.plan.user -= 1;
    world.start_again();
    assert_eq!(trusted_by_the_holder_of(&world), before);
}

#[test]
fn a_channel_that_begins_with_what_the_socket_for_acts_takes_changes_no_trust() {
    let laptop = Device::named("집 맥북", 164);
    let mut visited = Visited::by_the_personal_group_of("begins-with-an-act", &[&laptop]);
    let before = trusted_by_the_holder_of(&visited.world);
    assert_eq!(before.is_open, Some(true));
    for sent in [FromApp::RequestForANumber.to_bytes().unwrap(), turns_off()] {
        let mut visit = visited.is_asked_by(&laptop).opened();
        visit.writes(&sent);
        assert_eq!(visit.end(&mut visited.relay), EndReason::WindowLeft);
        assert_eq!(visit.messages(), []);
    }
    assert_eq!(trusted_by_the_holder_of(&visited.world), before);
}

#[test]
fn an_act_over_the_door_of_the_viewers_is_malformed_and_changes_no_trust() {
    let world = World::named("act-of-a-viewer");
    world.app().sets_up();
    let before = trusted_by_the_holder_of(&world);
    let mut window = Window::attached_to(&world);
    window.sends(&turns_off());
    assert!(window.is_closed_for(&Reason::MessageMalformed));
    assert_eq!(trusted_by_the_holder_of(&world), before);
}

#[test]
fn an_act_that_is_too_long_or_cut_and_a_request_with_a_byte_after_it_close_their_connections() {
    let world = World::named("too-long-or-cut");
    let person = world.app().sets_up();
    let before = trusted_by_the_holder_of(&world);
    let act = person.widens(Widening::TurnOn, ActNumber::from_bytes([5; 16]));
    let whole = FromApp::Act(act.to_bytes()).to_bytes().unwrap();
    let request = FromApp::RequestForANumber.to_bytes().unwrap();
    let held = kilobytes_of(world.process_of_the_holder());
    for sent in [
        u32::MAX.to_le_bytes().to_vec(),
        with_its_length(&whole[BYTES_OF_THE_LENGTH..whole.len() - 3]),
        with_its_length(&[&request[BYTES_OF_THE_LENGTH..], &[0]].concat()),
    ] {
        let stream = Way::to(&world.door_for_acts(), PATIENCE);
        let came = bytes_until_it_is_closed(stream, &sent);
        assert!(!answers_an_act_or_gives_a_number(&came), "{sent:?}");
    }
    grew_by_less_than_a_gibibyte(world.process_of_the_holder(), &held);
    assert_eq!(trusted_by_the_holder_of(&world), before);
}

#[test]
fn the_next_holder_after_a_kill_attaches_a_viewer_and_answers_an_act() {
    let mut world = World::named("after-a-kill");
    world.app().sets_up();
    world.kill();
    for door in [world.door_for_viewers(), world.door_for_acts()] {
        assert!(door.exists());
    }
    world.start();
    Window::attached_to(&world);
    assert_eq!(
        world.app().does(&Act::Narrow(Narrowing::TurnOff)),
        AnswerToAnAct::Accepted
    );
}
