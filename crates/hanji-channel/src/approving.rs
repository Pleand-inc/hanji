use crate::attempts::CodeOutcome;
use crate::code::Code;
use crate::failure::Failure;
use crate::noise::{Side, message_of, takes_the_message};
use crate::room::{
    Exchange, Opened, PairingEnd, ProvenLine, RoomMessage, Whole, WholeKind, end_from_the_other,
    end_told_in, whole_of_an_end,
};
use hanji_trust::bytes::{Unreadable, array_at_the_start, nothing_is_left};
use hanji_trust::{
    Card, DeviceId, Purpose, Record, Signature, bytes_of_statements, is_an_allowed_name,
};
use snow::HandshakeState;

const MILLISECONDS_OF_A_CODE: u64 = 300_000;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Introduction {
    pub card: Card,
    pub shown_name: String,
    pub is_name_taken: bool,
    pub digits: String,
    pub is_a_member_already: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ApprovingEvent {
    Send(Vec<u8>),
    CompareWithTheRecord,
    AskThePerson(Box<Introduction>),
    Joined,
    Ended(PairingEnd),
}

enum Step {
    Shown,
    Exchanging(Box<Exchange>),
    Confirming(Box<HandshakeState>),
    TakingTheCard(Box<ProvenLine>),
    Comparing(Box<ProvenLine>, Box<Card>),
    Asking(Box<ProvenLine>, Box<Card>),
    Approved(Box<ProvenLine>),
    Over,
}

pub struct Approving {
    code: Code,
    shown_at: u64,
    step: Step,
    outcome: CodeOutcome,
}

impl Approving {
    #[must_use]
    pub const fn begin(code: Code, now: u64) -> Self {
        Self {
            code,
            shown_at: now,
            step: Step::Shown,
            outcome: CodeOutcome::NobodyEntered,
        }
    }

    #[must_use]
    pub const fn code(&self) -> &Code {
        &self.code
    }

    #[must_use]
    pub const fn holds_until(&self) -> u64 {
        self.shown_at.saturating_add(MILLISECONDS_OF_A_CODE)
    }

    #[must_use]
    pub const fn outcome(&self) -> CodeOutcome {
        self.outcome
    }

    #[must_use]
    pub const fn is_over(&self) -> bool {
        matches!(self.step, Step::Over)
    }

    #[must_use]
    pub const fn may_be_approved(&self, now: u64) -> bool {
        matches!(self.step, Step::Asking(..)) && now < self.holds_until()
    }

    pub fn tick(&mut self, now: u64) -> Vec<ApprovingEvent> {
        match self.step {
            Step::Approved(_) | Step::Over => Vec::new(),
            Step::Shown
            | Step::Exchanging(_)
            | Step::Confirming(_)
            | Step::TakingTheCard(_)
            | Step::Comparing(..)
            | Step::Asking(..) => {
                if now < self.holds_until() {
                    Vec::new()
                } else {
                    self.end(PairingEnd::CodeExpired)
                }
            }
        }
    }

    pub fn entered(&mut self, now: u64) -> Vec<ApprovingEvent> {
        let expired = self.tick(now);
        if !expired.is_empty() || !matches!(self.step, Step::Shown) {
            return expired;
        }
        let (exchange, message) = Exchange::begin(&self.code, Side::Answering);
        self.outcome = CodeOutcome::Failed;
        self.step = Step::Exchanging(Box::new(exchange));
        vec![ApprovingEvent::Send(message.to_bytes())]
    }

    pub fn left(&mut self) -> Vec<ApprovingEvent> {
        self.over(PairingEnd::OtherEndLeft)
    }

    pub fn lost_the_relay(&mut self) -> Vec<ApprovingEvent> {
        self.over(PairingEnd::PairingBroken)
    }

    pub fn receive(&mut self, bytes: &[u8], now: u64) -> Vec<ApprovingEvent> {
        let expired = self.tick(now);
        if !expired.is_empty() {
            return expired;
        }
        let message = RoomMessage::read(bytes);
        match std::mem::replace(&mut self.step, Step::Over) {
            Step::Over => Vec::new(),
            Step::Shown => {
                self.step = Step::Shown;
                Vec::new()
            }
            Step::Exchanging(exchange) => {
                let handshake = match message {
                    Ok(RoomMessage::Exchange(content)) => {
                        exchange.finish(&content, Side::Answering)
                    }
                    Ok(
                        RoomMessage::Handshake(_) | RoomMessage::Sealed(_) | RoomMessage::Ended(_),
                    )
                    | Err(_) => Ok(None),
                };
                if let Ok(Some(handshake)) = handshake {
                    self.step = Step::Confirming(Box::new(handshake));
                    Vec::new()
                } else {
                    told(PairingEnd::CodeDidNotMatch)
                }
            }
            Step::Confirming(handshake) => self.confirm(*handshake, message),
            Step::TakingTheCard(line) => self.take_the_card(line, message),
            Step::Comparing(mut line, _) | Step::Asking(mut line, _) => {
                vec![ApprovingEvent::Ended(end_from_the_other(
                    &mut line, message,
                ))]
            }
            Step::Approved(line) => self.take_the_joining(line, message),
        }
    }

    fn confirm(
        &mut self,
        mut handshake: HandshakeState,
        message: Result<RoomMessage, Unreadable>,
    ) -> Vec<ApprovingEvent> {
        let is_proven = match message {
            Ok(RoomMessage::Handshake(content)) => takes_the_message(&mut handshake, &content),
            Ok(RoomMessage::Exchange(_) | RoomMessage::Sealed(_) | RoomMessage::Ended(_))
            | Err(_) => false,
        };
        if !is_proven {
            return told(PairingEnd::CodeDidNotMatch);
        }
        self.outcome = CodeOutcome::Matched;
        let answer = message_of(&mut handshake)
            .and_then(|answer| Ok((answer, ProvenLine::after(handshake)?)));
        match answer {
            Ok((answer, line)) => {
                self.step = Step::TakingTheCard(Box::new(line));
                vec![ApprovingEvent::Send(
                    RoomMessage::Handshake(answer).to_bytes(),
                )]
            }
            Err(_) => told(PairingEnd::PairingBroken),
        }
    }

    fn take_the_card(
        &mut self,
        mut line: Box<ProvenLine>,
        message: Result<RoomMessage, Unreadable>,
    ) -> Vec<ApprovingEvent> {
        let Ok(RoomMessage::Sealed(sealed)) = message else {
            return vec![ApprovingEvent::Ended(PairingEnd::PairingBroken)];
        };
        match line.open(&sealed) {
            Opened::Piece => {
                self.step = Step::TakingTheCard(line);
                Vec::new()
            }
            Opened::Whole(Whole {
                kind: WholeKind::Introduction,
                content,
            }) => match proven_card_in(&content, &line) {
                Some(card) if is_an_allowed_name(card.name()) => {
                    self.step = Step::Comparing(line, Box::new(card));
                    vec![ApprovingEvent::CompareWithTheRecord]
                }
                Some(_) => refused(&mut line, PairingEnd::NameNotAllowed),
                None => refused(&mut line, PairingEnd::KeysNotProven),
            },
            Opened::Whole(whole) => vec![ApprovingEvent::Ended(end_told_in(&whole))],
            Opened::Broken => vec![ApprovingEvent::Ended(PairingEnd::PairingBroken)],
        }
    }

    fn take_the_joining(
        &mut self,
        mut line: Box<ProvenLine>,
        message: Result<RoomMessage, Unreadable>,
    ) -> Vec<ApprovingEvent> {
        let Ok(RoomMessage::Sealed(sealed)) = message else {
            return vec![ApprovingEvent::Ended(PairingEnd::PairingBroken)];
        };
        match line.open(&sealed) {
            Opened::Piece => {
                self.step = Step::Approved(line);
                Vec::new()
            }
            Opened::Whole(Whole {
                kind: WholeKind::Joined,
                ..
            }) => vec![ApprovingEvent::Joined],
            Opened::Whole(whole) => vec![ApprovingEvent::Ended(end_told_in(&whole))],
            Opened::Broken => vec![ApprovingEvent::Ended(PairingEnd::PairingBroken)],
        }
    }

    pub fn compare_with(&mut self, record: &Record, unix_time: u64) -> Vec<ApprovingEvent> {
        match std::mem::replace(&mut self.step, Step::Over) {
            Step::Comparing(mut line, card) => {
                if record.names_another_device_under(card.keys()) {
                    return refused(&mut line, PairingEnd::KeysNotProven);
                }
                let name = record.name_of_a_new_device(&card);
                let introduction = Introduction {
                    shown_name: name.shown,
                    is_name_taken: name.is_taken,
                    digits: card.keys().digits(),
                    is_a_member_already: record.admits(card.identity(), unix_time),
                    card: (*card).clone(),
                };
                self.step = Step::Asking(line, card);
                vec![ApprovingEvent::AskThePerson(Box::new(introduction))]
            }
            step @ (Step::Shown
            | Step::Exchanging(_)
            | Step::Confirming(_)
            | Step::TakingTheCard(_)
            | Step::Asking(..)
            | Step::Approved(_)
            | Step::Over) => {
                self.step = step;
                Vec::new()
            }
        }
    }

    pub fn approve(
        &mut self,
        record: &Record,
        approving: DeviceId,
    ) -> Result<Vec<ApprovingEvent>, Failure> {
        let Step::Asking(line, card) = &mut self.step else {
            return Err(Failure::NotItsTurn);
        };
        if record.card_of(card.identity()).is_none() {
            return Err(Failure::NotApprovedInTheRecord);
        }
        let messages = line.seal(&Whole {
            kind: WholeKind::Record,
            content: [
                approving.bytes().as_slice(),
                &bytes_of_statements(&record.to_give()),
            ]
            .concat(),
        })?;
        if let Step::Asking(line, _) = std::mem::replace(&mut self.step, Step::Over) {
            self.step = Step::Approved(line);
        }
        Ok(messages.into_iter().map(ApprovingEvent::Send).collect())
    }

    pub fn refuse(&mut self) -> Vec<ApprovingEvent> {
        self.end(PairingEnd::NotApproved)
    }

    pub fn cancel(&mut self) -> Vec<ApprovingEvent> {
        self.end(PairingEnd::Cancelled)
    }

    fn end(&mut self, end: PairingEnd) -> Vec<ApprovingEvent> {
        match std::mem::replace(&mut self.step, Step::Over) {
            Step::Over => Vec::new(),
            Step::Shown => vec![ApprovingEvent::Ended(end)],
            Step::Exchanging(_) | Step::Confirming(_) => told(end),
            Step::TakingTheCard(mut line)
            | Step::Comparing(mut line, _)
            | Step::Asking(mut line, _)
            | Step::Approved(mut line) => refused(&mut line, end),
        }
    }

    fn over(&mut self, end: PairingEnd) -> Vec<ApprovingEvent> {
        match std::mem::replace(&mut self.step, Step::Over) {
            Step::Over => Vec::new(),
            Step::Shown
            | Step::Exchanging(_)
            | Step::Confirming(_)
            | Step::TakingTheCard(_)
            | Step::Comparing(..)
            | Step::Asking(..)
            | Step::Approved(_) => vec![ApprovingEvent::Ended(end)],
        }
    }
}

fn told(end: PairingEnd) -> Vec<ApprovingEvent> {
    vec![
        ApprovingEvent::Send(RoomMessage::Ended(end).to_bytes()),
        ApprovingEvent::Ended(end),
    ]
}

fn refused(line: &mut ProvenLine, end: PairingEnd) -> Vec<ApprovingEvent> {
    line.seal(&whole_of_an_end(end))
        .unwrap_or_default()
        .into_iter()
        .map(ApprovingEvent::Send)
        .chain([ApprovingEvent::Ended(end)])
        .collect()
}

fn proven_card_in(content: &[u8], line: &ProvenLine) -> Option<Card> {
    let (card, device_signature, approval_signature) = introduction_in(content).ok()?;
    let device_text = line.text_of(Purpose::DeviceKeyInAPairing, &card).ok()?;
    let approval_text = line.text_of(Purpose::ApprovalKeyInAPairing, &card).ok()?;
    let are_proven = card.keys().device().signed(&device_text, &device_signature)
        && card
            .keys()
            .approval()
            .signed(&approval_text, &approval_signature);
    are_proven.then_some(card)
}

fn introduction_in(content: &[u8]) -> Result<(Card, Signature, Signature), Unreadable> {
    let (device, rest) = array_at_the_start(content)?;
    let (approval, rest) = array_at_the_start(rest)?;
    let (card, rest) = Card::at_the_start(rest)?;
    nothing_is_left(rest)?;
    Ok((
        card,
        Signature::from_bytes(device),
        Signature::from_bytes(approval),
    ))
}
