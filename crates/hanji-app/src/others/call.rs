use std::fmt;

use hanji_channel::{
    Allowance, Asking, AskingEvent, Channel, ChannelEvent, ChannelSecret, Computer, EndReason,
    Message,
};
use hanji_holder::carrier::{Aside, Standing};
use hanji_trust::{Card, DeviceId, GroupId, Statement};
use nix::errno::Errno;

use crate::others::signer::{Signed, Signer};
use crate::others::why_not::WhyNot;
use crate::pipe::waiting::Interest;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Called {
    pub group: GroupId,
    pub card: Card,
}

impl Called {
    #[must_use]
    pub const fn device(&self) -> DeviceId {
        self.card.identity()
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CallEvent {
    IsOpen,
    Came(Vec<u8>),
    Statements(Vec<Statement>),
    OpenTheNext,
    NotOpened(WhyNot),
    Ended(EndReason),
    Cut,
}

enum Proof {
    NotDue,
    Due(Vec<u8>),
    BeingSigned(Aside<Signed>),
    Given,
}

enum Stage {
    WaitsForTheWay { gives_up_at: u64 },
    Asks(Box<Asking>, Proof),
    EndsOnceOpen(Box<Asking>, EndReason),
    IsOpen(Box<Channel>),
    IsOver,
}

pub struct Call {
    called: Called,
    stage: Stage,
    outgoing: Vec<Vec<u8>>,
}

impl fmt::Debug for Call {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let stage = match self.stage {
            Stage::WaitsForTheWay { .. } => "waits for the way",
            Stage::Asks(..) => "asks",
            Stage::EndsOnceOpen(..) => "ends once open",
            Stage::IsOpen(_) => "is open",
            Stage::IsOver => "is over",
        };
        formatter
            .debug_struct("Call")
            .field("called", &self.called)
            .field("stage", &stage)
            .finish_non_exhaustive()
    }
}

fn told_by(event: ChannelEvent) -> CallEvent {
    match event {
        ChannelEvent::Data(bytes) => CallEvent::Came(bytes),
        ChannelEvent::Statements(statements) => CallEvent::Statements(statements),
        ChannelEvent::OpenTheNext => CallEvent::OpenTheNext,
        ChannelEvent::Ended(reason) => CallEvent::Ended(reason),
        ChannelEvent::Cut => CallEvent::Cut,
    }
}

fn told_by_every(events: Vec<ChannelEvent>) -> Vec<CallEvent> {
    events.into_iter().map(told_by).collect()
}

impl Call {
    #[must_use]
    pub const fn to(called: Called, gives_up_at: u64) -> Self {
        Self {
            called,
            stage: Stage::WaitsForTheWay { gives_up_at },
            outgoing: Vec::new(),
        }
    }

    #[must_use]
    pub const fn called(&self) -> &Called {
        &self.called
    }

    #[must_use]
    pub const fn waits_for_the_way(&self) -> bool {
        matches!(self.stage, Stage::WaitsForTheWay { .. })
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        matches!(self.stage, Stage::IsOpen(_))
    }

    #[must_use]
    pub fn is_over(&self) -> bool {
        match &self.stage {
            Stage::IsOver => true,
            Stage::IsOpen(channel) => channel.is_over(),
            Stage::WaitsForTheWay { .. } | Stage::Asks(..) | Stage::EndsOnceOpen(..) => false,
        }
    }

    pub fn frames_for_the_way(&mut self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.outgoing)
    }

    pub fn the_way_is_there(&mut self, signer: &Signer, now: u64) {
        if !matches!(self.stage, Stage::WaitsForTheWay { .. }) {
            return;
        }
        let computer = Computer {
            group: self.called.group,
            own: signer.device(),
            card: self.called.card.clone(),
        };
        let secret = ChannelSecret::from_bytes(*signer.keys.secret.bytes());
        match Asking::begin(&computer, &secret, now) {
            Ok((asking, request)) => {
                self.stage = Stage::Asks(Box::new(asking), Proof::NotDue);
                self.outgoing.push(request);
            }
            Err(cause) => eprintln!("hanji-app: a channel was not asked for: {cause}"),
        }
    }

    pub fn the_way_is_cut(&mut self, why: WhyNot) -> Vec<CallEvent> {
        self.outgoing.clear();
        if matches!(self.stage, Stage::WaitsForTheWay { .. })
            && !why.stands_in_the_place_of_the_time()
        {
            return Vec::new();
        }
        self.is_lost_because(why)
    }

    pub fn is_not_connected(&mut self) -> Vec<CallEvent> {
        if matches!(self.stage, Stage::WaitsForTheWay { .. }) {
            return Vec::new();
        }
        self.is_lost_because(WhyNot::NotConnected)
    }

    fn is_lost_because(&mut self, why: WhyNot) -> Vec<CallEvent> {
        match std::mem::replace(&mut self.stage, Stage::IsOver) {
            Stage::WaitsForTheWay { .. } | Stage::Asks(..) => vec![CallEvent::NotOpened(why)],
            Stage::IsOpen(mut channel) => told_by_every(channel.lost()),
            Stage::EndsOnceOpen(..) | Stage::IsOver => Vec::new(),
        }
    }

    pub fn receive(&mut self, bytes: &[u8], now: u64) -> Vec<CallEvent> {
        let Ok(message) = Message::read(bytes) else {
            return Vec::new();
        };
        match &mut self.stage {
            Stage::WaitsForTheWay { .. } | Stage::IsOver => Vec::new(),
            Stage::Asks(asking, _) => {
                let event = asking.receive(&message, now);
                self.take_from_the_asking(event)
            }
            Stage::EndsOnceOpen(asking, reason) => {
                let (event, reason) = (asking.receive(&message, now), *reason);
                self.end_what_opened(event, reason);
                Vec::new()
            }
            Stage::IsOpen(channel) => {
                let events = match &message {
                    Message::Frame(frame) if frame.number == channel.call().number => {
                        channel.receive(&frame.content, now)
                    }
                    Message::NotOpen(number) if *number == channel.call().number => channel.lost(),
                    Message::Frame(_)
                    | Message::NotOpen(_)
                    | Message::Answer(_)
                    | Message::Refused(..)
                    | Message::Request(_)
                    | Message::RequestOfAnotherVersion { .. } => Vec::new(),
                };
                for event in &events {
                    if let ChannelEvent::Data(bytes) = event {
                        channel.handled(bytes.len(), now);
                    }
                }
                told_by_every(events)
            }
        }
    }

    fn take_from_the_asking(&mut self, event: Option<AskingEvent>) -> Vec<CallEvent> {
        match event {
            None => Vec::new(),
            Some(AskingEvent::Sign(text)) => {
                if let Stage::Asks(_, proof) = &mut self.stage {
                    *proof = Proof::Due(text);
                }
                Vec::new()
            }
            Some(AskingEvent::Opened(channel)) => {
                self.stage = Stage::IsOpen(channel);
                vec![CallEvent::IsOpen]
            }
            Some(AskingEvent::Ended(end)) => {
                self.stage = Stage::IsOver;
                vec![CallEvent::NotOpened(WhyNot::of_an_attempt(end))]
            }
        }
    }

    fn end_what_opened(&mut self, event: Option<AskingEvent>, reason: EndReason) {
        match event {
            None | Some(AskingEvent::Sign(_)) => {}
            Some(AskingEvent::Opened(mut channel)) => {
                channel.end(reason);
                self.stage = Stage::IsOpen(channel);
            }
            Some(AskingEvent::Ended(_)) => self.stage = Stage::IsOver,
        }
    }

    pub fn advance(&mut self, signer: &Signer, now: u64) -> Vec<CallEvent> {
        match &mut self.stage {
            Stage::IsOver => Vec::new(),
            Stage::WaitsForTheWay { gives_up_at } => {
                if now < *gives_up_at {
                    return Vec::new();
                }
                self.stage = Stage::IsOver;
                vec![CallEvent::NotOpened(WhyNot::RelayNotReached)]
            }
            Stage::IsOpen(channel) => told_by_every(channel.tick(now)),
            Stage::EndsOnceOpen(asking, reason) => {
                let (event, reason) = (asking.tick(now), *reason);
                self.end_what_opened(event, reason);
                Vec::new()
            }
            Stage::Asks(asking, proof) => {
                let event = asking.tick(now);
                if event.is_none() {
                    self.outgoing.extend(prove((asking, proof), signer));
                }
                self.take_from_the_asking(event)
            }
        }
    }

    pub fn write(&mut self, bytes: &[u8]) {
        if let Stage::IsOpen(channel) = &mut self.stage {
            channel.write(bytes);
        }
    }

    pub fn give(&mut self, statements: &[Statement]) {
        if let Stage::IsOpen(channel) = &mut self.stage {
            channel.give(statements);
        }
    }

    pub fn end(&mut self, reason: EndReason) {
        self.stage = match std::mem::replace(&mut self.stage, Stage::IsOver) {
            Stage::IsOpen(mut channel) => {
                channel.end(reason);
                Stage::IsOpen(channel)
            }
            Stage::Asks(asking, Proof::Given) => Stage::EndsOnceOpen(asking, reason),
            before @ Stage::EndsOnceOpen(..) => before,
            Stage::Asks(_, Proof::NotDue | Proof::Due(_) | Proof::BeingSigned(_))
            | Stage::WaitsForTheWay { .. }
            | Stage::IsOver => Stage::IsOver,
        };
    }

    #[must_use]
    pub fn frames_on_the_way(&self) -> Option<usize> {
        match &self.stage {
            Stage::IsOpen(channel) => Some(channel.frames_on_the_way()),
            Stage::WaitsForTheWay { .. }
            | Stage::Asks(..)
            | Stage::EndsOnceOpen(..)
            | Stage::IsOver => None,
        }
    }

    pub fn next_frame(&mut self, allowance: Allowance, now: u64) -> Option<Vec<u8>> {
        let Stage::IsOpen(channel) = &mut self.stage else {
            return None;
        };
        channel
            .next_frame(allowance, now)
            .inspect_err(|cause| eprintln!("hanji-app: a frame was not sealed: {cause}"))
            .ok()
            .flatten()
    }

    pub fn interests(&self) -> Result<Vec<Interest>, Errno> {
        match &self.stage {
            Stage::Asks(_, Proof::BeingSigned(signature)) => {
                Ok(vec![Interest::to_read(signature)?])
            }
            Stage::Asks(_, Proof::NotDue | Proof::Due(_) | Proof::Given)
            | Stage::EndsOnceOpen(..)
            | Stage::WaitsForTheWay { .. }
            | Stage::IsOpen(_)
            | Stage::IsOver => Ok(Vec::new()),
        }
    }

    #[must_use]
    pub fn wakes_at(&self, allowance: Option<Allowance>) -> Option<u64> {
        match &self.stage {
            Stage::WaitsForTheWay { gives_up_at } => Some(*gives_up_at),
            Stage::Asks(_, Proof::Due(_)) => Some(0),
            Stage::Asks(asking, Proof::NotDue | Proof::BeingSigned(_) | Proof::Given)
            | Stage::EndsOnceOpen(asking, _) => Some(asking.is_given_up_at()),
            Stage::IsOpen(channel) => {
                channel.acts_next_at(allowance.unwrap_or(Allowance::AcknowledgementsAlone))
            }
            Stage::IsOver => None,
        }
    }
}

fn prove((asking, proof): (&mut Asking, &mut Proof), signer: &Signer) -> Option<Vec<u8>> {
    match std::mem::replace(proof, Proof::NotDue) {
        Proof::NotDue => None,
        Proof::Given => {
            *proof = Proof::Given;
            None
        }
        Proof::Due(text) => {
            match signer.sign(text) {
                Ok(signature) => *proof = Proof::BeingSigned(signature),
                Err(cause) => eprintln!("hanji-app: the signing was not started: {cause}"),
            }
            None
        }
        Proof::BeingSigned(signature) => match signature.standing() {
            Standing::Working => {
                *proof = Proof::BeingSigned(signature);
                None
            }
            Standing::Done(Ok(signature)) => asking
                .prove(&signature)
                .inspect(|_| *proof = Proof::Given)
                .inspect_err(|cause| eprintln!("hanji-app: a proof was not written: {cause}"))
                .ok(),
            Standing::Done(Err(cause)) => {
                eprintln!("hanji-app: a proof was not signed: {cause}");
                None
            }
            Standing::Lost => None,
        },
    }
}
