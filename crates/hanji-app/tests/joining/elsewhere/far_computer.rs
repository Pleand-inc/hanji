#![cfg(test)]

use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

use hanji_channel::{
    Allowance, Carried, Channel, ChannelEvent, EarlyRefusal, EndReason, KnownRequest, Message,
    Openings, Request, VERSION,
};
use hanji_protocol::tabs::Tab;
use hanji_trust::{Card, DeviceId, Statement};

use super::clocks_of_a_test::milliseconds;
use super::device::Device;
use crate::holder_of_a_test::HolderOfATest;
use crate::world::tabs;

const BYTES_READ_AT_ONCE: usize = 65_536;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answering {
    Opens,
    IsNotConnected,
    LacksItsDeviceKey,
    RefusesAsNotLetIn,
    RefusesAsNotAMember,
    SpeaksAnotherVersion,
    SpeaksALaterVersion,
}

struct Line {
    channel: Channel,
    stream: UnixStream,
}

pub struct FarComputer {
    pub device: Device,
    pub holder: HolderOfATest,
    pub answering: Answering,
    pub is_deaf: bool,
    pub holds_back_that_it_opened: bool,
    held_back: Vec<Vec<u8>>,
    pub ended: Vec<EndReason>,
    pub statements: Vec<Statement>,
    pub count_of_the_openings: usize,
    socket: PathBuf,
    card_of_the_app: Card,
    openings: Openings,
    lines: Vec<Line>,
}

pub fn tabs_named_after(name: &str, count: u64) -> Vec<Tab> {
    tabs(count)
        .into_iter()
        .map(|tab| Tab {
            name: format!("{name} {}", tab.number.0),
            ..tab
        })
        .collect()
}

impl Line {
    fn advance(&mut self) -> Vec<Vec<u8>> {
        let mut bytes = vec![0; BYTES_READ_AT_ONCE];
        loop {
            match self.stream.read(&mut bytes) {
                Ok(0) => {
                    self.channel.end(EndReason::HandedOver);
                    break;
                }
                Ok(count) => self.channel.write(&bytes[..count]),
                Err(cause) if cause.kind() == ErrorKind::WouldBlock => break,
                Err(cause) => panic!("the holder of another computer: {cause}"),
            }
        }
        let mut frames = Vec::new();
        while let Some(frame) = self
            .channel
            .next_frame(Allowance::EveryFrame, milliseconds())
            .unwrap()
        {
            frames.push(frame);
        }
        frames
    }
}

impl FarComputer {
    pub fn of(device: Device, (socket, card_of_the_app): (PathBuf, Card)) -> Self {
        let mut holder = HolderOfATest::with(tabs_named_after(device.card().name(), 3));
        holder.number = 9;
        holder.begin(&socket);
        Self {
            openings: Openings::at(device.id(), device.secret()),
            device,
            holder,
            answering: Answering::Opens,
            is_deaf: false,
            holds_back_that_it_opened: false,
            held_back: Vec::new(),
            ended: Vec::new(),
            statements: Vec::new(),
            count_of_the_openings: 0,
            socket,
            card_of_the_app,
            lines: Vec::new(),
        }
    }

    pub fn id(&self) -> DeviceId {
        self.device.id()
    }

    pub fn has_an_open_channel(&self) -> bool {
        !self.lines.is_empty()
    }

    pub fn loses_its_line(&mut self) {
        self.lines.clear();
    }

    pub fn ends_the_channel_with(&mut self, reason: EndReason) {
        self.lines.last_mut().unwrap().channel.end(reason);
    }

    pub fn takes_statements_along(&mut self, statements: &[Statement]) {
        self.lines.last_mut().unwrap().channel.give(statements);
    }

    pub fn receive(&mut self, content: &[u8]) -> Option<Vec<u8>> {
        if self.is_deaf {
            return None;
        }
        match Message::read(content).unwrap() {
            Message::Request(request) => self.answer(request),
            Message::Frame(frame) if self.openings.holds(frame.number) => {
                let answer = self.take_the_proof(&frame);
                self.held_back.push(answer);
                None
            }
            Message::Frame(frame) => self.take_the_frame(&frame),
            other @ (Message::RequestOfAnotherVersion { .. }
            | Message::Answer(_)
            | Message::Refused(..)
            | Message::NotOpen(_)) => {
                panic!("{other:?} came to a computer that nobody asked")
            }
        }
    }

    fn answer(&mut self, request: Request) -> Option<Vec<u8>> {
        let version_of_the_holder = match self.answering {
            Answering::SpeaksAnotherVersion => VERSION - 1,
            Answering::SpeaksALaterVersion => VERSION + 1,
            Answering::Opens
            | Answering::IsNotConnected
            | Answering::LacksItsDeviceKey
            | Answering::RefusesAsNotLetIn
            | Answering::RefusesAsNotAMember => VERSION,
        };
        if version_of_the_holder != VERSION {
            let refusal = EarlyRefusal::VersionNotSupported {
                version_of_the_holder,
            };
            return Some(Message::Refused(request.call.number, refusal).to_bytes());
        }
        let known = KnownRequest::of(request, &self.card_of_the_app).unwrap();
        self.openings.take_a_request(&known, milliseconds())
    }

    fn take_the_proof(&mut self, frame: &Carried) -> Vec<u8> {
        let proven = self.openings.take_a_proof(frame, milliseconds()).unwrap();
        let text = proven.text_to_sign();
        let signature = self.device.proves(&text);
        match self.answering {
            Answering::RefusesAsNotLetIn => proven.refuse_as_not_let_in(&signature).unwrap(),
            Answering::RefusesAsNotAMember => proven.refuse_as_not_a_member(&signature).unwrap(),
            Answering::LacksItsDeviceKey => {
                let another = Device::named("다른 맥", 99);
                let forged = self.device.with_the_device_key_of(&another).proves(&text);
                proven.open(&forged, milliseconds()).unwrap().1
            }
            Answering::Opens
            | Answering::IsNotConnected
            | Answering::SpeaksAnotherVersion
            | Answering::SpeaksALaterVersion => {
                let (channel, answer) = proven.open(&signature, milliseconds()).unwrap();
                let stream = UnixStream::connect(&self.socket).unwrap();
                stream.set_nonblocking(true).unwrap();
                self.lines.push(Line { channel, stream });
                self.count_of_the_openings += 1;
                answer
            }
        }
    }

    fn take_the_frame(&mut self, frame: &Carried) -> Option<Vec<u8>> {
        let called = self
            .lines
            .iter_mut()
            .find(|line| line.channel.call().number == frame.number);
        let Some(line) = called else {
            return Some(Message::NotOpen(frame.number).to_bytes());
        };
        for event in line.channel.receive(&frame.content, milliseconds()) {
            match event {
                ChannelEvent::Data(bytes) => {
                    line.stream.write_all(&bytes).unwrap_or_default();
                    line.channel.handled(bytes.len(), milliseconds());
                }
                ChannelEvent::Statements(statements) => self.statements.extend(statements),
                ChannelEvent::Ended(reason) => self.ended.push(reason),
                ChannelEvent::OpenTheNext | ChannelEvent::Cut => {
                    panic!("{event:?} in a channel that is new")
                }
            }
        }
        None
    }

    pub fn advance(&mut self) -> Vec<Vec<u8>> {
        self.holder.advance();
        if self.holds_back_that_it_opened {
            return Vec::new();
        }
        let mut frames = std::mem::take(&mut self.held_back);
        frames.extend(self.lines.iter_mut().flat_map(Line::advance));
        self.lines.retain(|line| !line.channel.is_over());
        frames
    }
}
