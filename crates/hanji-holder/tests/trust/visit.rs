#![cfg(test)]

use std::time::{Duration, Instant};

use hanji_channel::{
    Allowance, Asking, AskingEvent, AttemptEnd, Channel, ChannelEvent, Computer, EndReason,
    Envelope, Message,
};
use hanji_holder::carrier::now;
use hanji_protocol::first::FirstMessage;
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::versions::{SPOKEN, Versions};
use hanji_trust::{Card, DeviceId, GroupId, Statement};

use crate::device::Device;
use crate::relay_of_a_test::Guest;
use crate::world::PATIENCE;

const SHORT_LOOK: Duration = Duration::from_millis(20);
const LONG_ENOUGH_FOR_AN_ANSWER: Duration = Duration::from_secs(3);

pub enum Asked {
    Opened(Box<Visit>),
    Refused(AttemptEnd),
    NotAnswered,
}

pub struct Visit {
    pub device: DeviceId,
    pub channel: Channel,
    pub statements: Vec<Statement>,
    pub ended: Option<EndReason>,
    pub data: Vec<u8>,
}

pub fn first_message_that_names(versions: Versions) -> Vec<u8> {
    let first = FirstMessage {
        versions,
        purpose: Purpose::Attach,
        version_of_the_program: "0.0.1".to_owned(),
    };
    first.to_bytes().unwrap()
}

pub fn first_message() -> Vec<u8> {
    first_message_that_names(SPOKEN)
}

pub fn asks(device: &Device, (group, computer): (GroupId, &Card), relay: &mut Guest) -> Asked {
    let computer = Computer {
        group,
        own: device.id(),
        card: computer.clone(),
    };
    let passes = |relay: &Guest, content| relay.says(&Envelope::FromAMember(device.id(), content));
    let (mut asking, request) = Asking::begin(&computer, &device.secret(), now()).unwrap();
    passes(relay, request);
    let channel = (device.id(), asking.call().number);
    while let Some(message) = relay.message_in(channel, LONG_ENOUGH_FOR_AN_ANSWER) {
        match asking.receive(&message, now()) {
            None => {}
            Some(AskingEvent::Sign(text)) => {
                passes(relay, asking.prove(&device.proves(&text)).unwrap());
            }
            Some(AskingEvent::Opened(channel)) => {
                return Asked::Opened(Box::new(Visit {
                    device: device.id(),
                    channel: *channel,
                    statements: Vec::new(),
                    ended: None,
                    data: Vec::new(),
                }));
            }
            Some(AskingEvent::Ended(end)) => return Asked::Refused(end),
        }
    }
    Asked::NotAnswered
}

impl Asked {
    pub fn opened(self) -> Visit {
        match self {
            Self::Opened(visit) => *visit,
            Self::Refused(end) => panic!("the channel was refused: {end:?}"),
            Self::NotAnswered => panic!("the holder did not answer"),
        }
    }

    pub fn refusal(self) -> Option<AttemptEnd> {
        match self {
            Self::Opened(_) => panic!("the channel opened"),
            Self::Refused(end) => Some(end),
            Self::NotAnswered => None,
        }
    }
}

impl Visit {
    pub fn writes(&mut self, bytes: &[u8]) {
        self.channel.write(bytes);
    }

    pub fn sends(&mut self, relay: &Guest) {
        while let Some(frame) = self
            .channel
            .next_frame(Allowance::EveryFrame, now())
            .unwrap()
        {
            relay.says(&Envelope::FromAMember(self.device, frame));
        }
    }

    pub fn sends_a_changed_frame(&mut self, relay: &Guest) {
        self.channel.write(&[1]);
        let mut frame = self
            .channel
            .next_frame(Allowance::EveryFrame, now())
            .unwrap()
            .unwrap();
        *frame.last_mut().unwrap() ^= 1;
        relay.says(&Envelope::FromAMember(self.device, frame));
    }

    fn takes(&mut self, event: ChannelEvent) {
        match event {
            ChannelEvent::Data(bytes) => {
                self.channel.handled(bytes.len(), now());
                self.data.extend(bytes);
            }
            ChannelEvent::Statements(statements) => self.statements.extend(statements),
            ChannelEvent::Ended(reason) => self.ended = Some(reason),
            ChannelEvent::OpenTheNext | ChannelEvent::Cut => {
                panic!("{event:?} in a channel that is new")
            }
        }
    }

    pub fn goes_on(&mut self, relay: &mut Guest) {
        self.sends(relay);
        let channel = (self.device, self.channel.call().number);
        if let Some(Message::Frame(frame)) = relay.message_in(channel, SHORT_LOOK) {
            for event in self.channel.receive(&frame.content, now()) {
                self.takes(event);
            }
        }
    }

    pub fn goes_on_until(
        &mut self,
        relay: &mut Guest,
        (what, is_so): (&str, impl Fn(&Self) -> bool),
    ) {
        let began = Instant::now();
        while !is_so(self) {
            assert!(began.elapsed() < PATIENCE, "waited for {what}");
            self.goes_on(relay);
        }
    }

    pub fn messages(&self) -> Vec<FromHolder> {
        let mut messages = Vec::new();
        let mut rest = self.data.as_slice();
        while let Some((message, after)) = message_at_the_start(rest).unwrap() {
            messages.push(FromHolder::read(message).unwrap());
            rest = after;
        }
        messages
    }

    pub fn is_greeted(&mut self, relay: &mut Guest) {
        self.writes(&first_message());
        self.goes_on_until(
            relay,
            ("the first answer", |visit| {
                matches!(visit.messages().first(), Some(FromHolder::FirstAnswer(_)))
            }),
        );
    }

    pub fn end(&mut self, relay: &mut Guest) -> EndReason {
        self.goes_on_until(
            relay,
            ("the end of a channel", |visit| visit.ended.is_some()),
        );
        self.ended.unwrap()
    }
}
