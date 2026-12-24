use crate::channel::Channel;
use crate::failure::Failure;
use crate::frame::Frame;
use crate::message::{Call, Carried, ChannelNumber, EarlyRefusal, Message, Request, VERSION};
use crate::noise::{ChannelSecret, Line, Side, message_of, takes_the_message};
use crate::openings::{MILLISECONDS_OF_AN_OPENING, ProvenAnswer, answer_in};
use hanji_trust::{Card, DeviceId, GroupId, Purpose, Signature, SigningKey, text_for};
use snow::HandshakeState;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Computer {
    pub group: GroupId,
    pub own: DeviceId,
    pub card: Card,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttemptEnd {
    NotAnswered,
    OtherEndNotProven,
    VersionNotSupported { version_of_the_holder: u16 },
    TooManyOpenings,
    NotLetIn,
    NotAMember,
}

pub enum AskingEvent {
    Sign(Vec<u8>),
    Opened(Box<Channel>),
    Ended(AttemptEnd),
}

enum Step {
    WaitingForTheAnswer(Box<HandshakeState>),
    Signing(Box<Line>),
    WaitingForTheProof(Box<Line>),
    Over,
}

pub struct Asking {
    call: Call,
    key_of_the_other: SigningKey,
    began_at: u64,
    step: Step,
}

impl Asking {
    pub fn begin(
        computer: &Computer,
        secret: &ChannelSecret,
        now: u64,
    ) -> Result<(Self, Vec<u8>), Failure> {
        let call = Call {
            number: ChannelNumber::draw()?,
            group: computer.group,
            asking: computer.own,
            answering: computer.card.identity(),
        };
        let mut handshake =
            call.handshake((secret, computer.card.keys().channel()), Side::Asking)?;
        let request = Message::Request(Request {
            call,
            handshake: message_of(&mut handshake)?,
        });
        let asking = Self {
            call,
            key_of_the_other: *computer.card.keys().device(),
            began_at: now,
            step: Step::WaitingForTheAnswer(Box::new(handshake)),
        };
        Ok((asking, request.to_bytes()))
    }

    #[must_use]
    pub const fn call(&self) -> &Call {
        &self.call
    }

    #[must_use]
    pub const fn is_given_up_at(&self) -> u64 {
        self.began_at.saturating_add(MILLISECONDS_OF_AN_OPENING)
    }

    pub fn tick(&mut self, now: u64) -> Option<AskingEvent> {
        if now < self.is_given_up_at() {
            None
        } else {
            self.end(AttemptEnd::NotAnswered)
        }
    }

    pub fn not_connected(&mut self) -> Option<AskingEvent> {
        self.end(AttemptEnd::NotAnswered)
    }

    fn end(&mut self, end: AttemptEnd) -> Option<AskingEvent> {
        match std::mem::replace(&mut self.step, Step::Over) {
            Step::Over => None,
            Step::WaitingForTheAnswer(_) | Step::Signing(_) | Step::WaitingForTheProof(_) => {
                Some(AskingEvent::Ended(end))
            }
        }
    }

    pub fn receive(&mut self, message: &Message, now: u64) -> Option<AskingEvent> {
        let given_up = self.tick(now);
        if given_up.is_some() || message.number() != self.call.number {
            return given_up;
        }
        match message {
            Message::Answer(answer) => self.take_the_answer(answer),
            Message::Frame(frame) => self.take_the_proof(frame, now),
            Message::Refused(_, refusal) => self.take_a_refusal(*refusal),
            Message::NotOpen(_) => self.not_connected(),
            Message::Request(_) | Message::RequestOfAnotherVersion { .. } => None,
        }
    }

    fn take_a_refusal(&mut self, refusal: EarlyRefusal) -> Option<AskingEvent> {
        match refusal {
            EarlyRefusal::VersionNotSupported {
                version_of_the_holder,
            } if version_of_the_holder == VERSION => None,
            EarlyRefusal::VersionNotSupported {
                version_of_the_holder,
            } => self.end(AttemptEnd::VersionNotSupported {
                version_of_the_holder,
            }),
            EarlyRefusal::TooManyOpenings => self.end(AttemptEnd::TooManyOpenings),
        }
    }

    fn take_the_answer(&mut self, answer: &Carried) -> Option<AskingEvent> {
        match std::mem::replace(&mut self.step, Step::Over) {
            Step::WaitingForTheAnswer(mut handshake) => {
                let line = takes_the_message(&mut handshake, &answer.content)
                    .then(|| Line::after(*handshake));
                if let Some(Ok(line)) = line {
                    let text = text_for(Purpose::AskingEndOfAChannel, line.handshake_hash());
                    self.step = Step::Signing(Box::new(line));
                    Some(AskingEvent::Sign(text))
                } else {
                    Some(AskingEvent::Ended(AttemptEnd::OtherEndNotProven))
                }
            }
            step @ (Step::Signing(_) | Step::WaitingForTheProof(_) | Step::Over) => {
                self.step = step;
                None
            }
        }
    }

    pub fn prove(&mut self, signature: &Signature) -> Result<Vec<u8>, Failure> {
        let Step::Signing(line) = &mut self.step else {
            return Err(Failure::NotItsTurn);
        };
        let content = line.seal(&Frame::Proof(signature.bytes().to_vec()).to_bytes())?;
        if let Step::Signing(line) = std::mem::replace(&mut self.step, Step::Over) {
            self.step = Step::WaitingForTheProof(line);
        }
        let message = Message::Frame(Carried {
            number: self.call.number,
            content,
        });
        Ok(message.to_bytes())
    }

    fn take_the_proof(&mut self, frame: &Carried, now: u64) -> Option<AskingEvent> {
        match std::mem::replace(&mut self.step, Step::Over) {
            Step::WaitingForTheProof(mut line) => {
                let answer = line
                    .open(&frame.content)
                    .and_then(|plain| answer_in(&plain, &line, &self.key_of_the_other));
                Some(match answer {
                    Some(ProvenAnswer::Open) => AskingEvent::Opened(Box::new(Channel::opened(
                        *line,
                        (self.call, Side::Asking),
                        now,
                    ))),
                    Some(ProvenAnswer::NotLetIn) => AskingEvent::Ended(AttemptEnd::NotLetIn),
                    Some(ProvenAnswer::NotAMember) => AskingEvent::Ended(AttemptEnd::NotAMember),
                    None => AskingEvent::Ended(AttemptEnd::OtherEndNotProven),
                })
            }
            Step::Signing(_) => Some(AskingEvent::Ended(AttemptEnd::OtherEndNotProven)),
            step @ (Step::WaitingForTheAnswer(_) | Step::Over) => {
                self.step = step;
                None
            }
        }
    }
}
