#![cfg(test)]

use std::time::Duration;

use hanji_channel::{
    Allowance, Asking, AskingEvent, AttemptEnd, Carried, Channel, ChannelNumber, Computer,
    EndReason, Envelope, MOST_UNPROVEN_OPENINGS, Message,
};
use hanji_holder::carrier::now;

use crate::device::Device;
use crate::kept_channel::{are_attached_now, is_answered, waits_for_the_attached};
use crate::shared_terminal::SharedTerminal;
use crate::visit::Visit;
use crate::visited::Visited;
use crate::world::{PATIENCE, wait_until};

const LONG_ENOUGH_TO_OPEN: Duration = Duration::from_secs(1);
const NUMBER_THAT_NOBODY_OPENED: ChannelNumber = ChannelNumber::from_bytes([5; 16]);

struct SeenByTheRelay {
    messages: Vec<Vec<u8>>,
    channel: Channel,
}

fn is_attached(visited: &mut Visited, device: &Device) -> Visit {
    let mut visit = visited.is_asked_by(device).opened();
    visit.is_greeted(&mut visited.relay);
    visit
}

fn begins_to_ask(visited: &Visited, device: &Device) -> (Asking, Vec<u8>) {
    let computer = Computer {
        group: visited.group,
        own: device.id(),
        card: visited.person.card.clone(),
    };
    Asking::begin(&computer, &device.secret(), now()).unwrap()
}

fn opening_seen_by_the_relay(visited: &mut Visited, device: &Device) -> SeenByTheRelay {
    let (mut asking, request) = begins_to_ask(visited, device);
    let mut messages = vec![request];
    loop {
        let sent = messages.last().unwrap().clone();
        visited
            .relay
            .says(&Envelope::FromAMember(device.id(), sent));
        let answer = visited.relay.content_to(device.id(), PATIENCE).unwrap();
        match asking.receive(&Message::read(&answer).unwrap(), now()) {
            Some(AskingEvent::Sign(text)) => {
                messages.push(asking.prove(&device.proves(&text)).unwrap());
            }
            Some(AskingEvent::Opened(channel)) => {
                return SeenByTheRelay {
                    messages,
                    channel: *channel,
                };
            }
            Some(AskingEvent::Ended(end)) => panic!("the channel was refused: {end:?}"),
            None => panic!("an answer that is not of the opening"),
        }
    }
}

fn count_of_the_opened(visited: &Visited) -> usize {
    let log = visited.world.access_log();
    log.iter()
        .filter(|line| line.event == "channel-opened")
        .count()
}

#[test]
fn messages_of_an_earlier_opening_open_nothing_and_the_open_channel_goes_on() {
    let (laptop, tablet) = (Device::named("집 맥북", 210), Device::named("둘째 맥", 211));
    let mut visited = Visited::by_the_personal_group_of("replayed", &[&laptop, &tablet]);
    let mut open = is_attached(&mut visited, &tablet);
    let SeenByTheRelay {
        messages,
        mut channel,
    } = opening_seen_by_the_relay(&mut visited, &laptop);
    waits_for_the_attached(&mut visited.app, &[&laptop, &tablet]);
    channel.end(EndReason::WindowLeft);
    while let Some(frame) = channel.next_frame(Allowance::EveryFrame, now()).unwrap() {
        visited
            .relay
            .says(&Envelope::FromAMember(laptop.id(), frame));
    }
    waits_for_the_attached(&mut visited.app, &[&tablet]);
    let before = count_of_the_opened(&visited);
    for message in messages {
        visited
            .relay
            .says(&Envelope::FromAMember(laptop.id(), message));
    }
    while visited
        .relay
        .content_to(laptop.id(), LONG_ENOUGH_TO_OPEN)
        .is_some()
    {}
    is_answered(&mut open, &mut visited.relay);
    are_attached_now(&mut visited.app, &[&tablet]);
    assert_eq!(count_of_the_opened(&visited), before);
}

#[test]
fn a_ninth_unproven_opening_is_refused_and_the_open_channel_goes_on() {
    let tablet = Device::named("둘째 맥", 212);
    let asking = (213..=221)
        .map(|number| Device::named("묻는 맥", number))
        .collect::<Vec<_>>();
    let members = asking.iter().chain([&tablet]).collect::<Vec<_>>();
    let mut visited = Visited::by_the_personal_group_of("ninth-opening", &members);
    let mut open = is_attached(&mut visited, &tablet);
    let (ninth, first_eight) = asking.split_last().unwrap();
    assert_eq!(first_eight.len(), MOST_UNPROVEN_OPENINGS);
    for device in first_eight {
        let (_, request) = begins_to_ask(&visited, device);
        visited
            .relay
            .says(&Envelope::FromAMember(device.id(), request));
    }
    for device in first_eight {
        let answer = visited.relay.content_to(device.id(), PATIENCE).unwrap();
        assert!(matches!(Message::read(&answer), Ok(Message::Answer(_))));
    }
    assert_eq!(
        visited.is_asked_by(ninth).refusal(),
        Some(AttemptEnd::TooManyOpenings)
    );
    is_answered(&mut open, &mut visited.relay);
    are_attached_now(&mut visited.app, &[&tablet]);
}

#[test]
fn a_frame_of_a_channel_that_is_not_open_leaves_the_open_ones_as_they_are() {
    let (laptop, tablet) = (Device::named("집 맥북", 222), Device::named("둘째 맥", 223));
    let mut visited = Visited::by_the_personal_group_of("stray-beside", &[&laptop, &tablet]);
    let mut of_the_laptop = is_attached(&mut visited, &laptop);
    let mut of_the_tablet = is_attached(&mut visited, &tablet);
    let stray = Message::Frame(Carried {
        number: NUMBER_THAT_NOBODY_OPENED,
        content: vec![1; 40],
    });
    visited
        .relay
        .says(&Envelope::FromAMember(laptop.id(), stray.to_bytes()));
    for visit in [&mut of_the_laptop, &mut of_the_tablet] {
        is_answered(visit, &mut visited.relay);
    }
    are_attached_now(&mut visited.app, &[&laptop, &tablet]);
}

#[test]
fn a_device_that_lacks_a_key_of_a_member_starts_touches_and_names_no_terminal() {
    let laptop = Device::named("집 맥북", 224);
    let mut visited = Visited::by_the_personal_group_of("lacks-a-key", &[&laptop]);
    let mut terminal = SharedTerminal::in_the(&visited.world);
    let mut without_the_channel_key = Device::named("집 맥북", 224);
    without_the_channel_key.person.card = laptop.card().clone();
    let without_the_device_key = laptop.with_the_device_key_of(&Device::named("다른 맥", 225));
    wait_until("a program that started", || {
        visited.world.text_of_the_log().contains("program-started")
    });
    let before = visited.world.text_of_the_log();
    for device in [&without_the_channel_key, &without_the_device_key] {
        let end = visited.is_asked_by(device).refusal();
        assert_eq!(end, None);
    }
    are_attached_now(&mut visited.app, &[]);
    assert_eq!(visited.world.text_of_the_log(), before);
    terminal.goes_on_after_reading_only(&[]);
}
