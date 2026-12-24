use crate::channel::Channel;
use crate::failure::Failure;
use crate::frame::Frame;
use crate::message::{Call, Carried, ChannelNumber, EarlyRefusal, Message, Request, VERSION};
use crate::noise::{ChannelSecret, Line, Side, message_of, takes_the_message};
use hanji_trust::bytes::{array_at_the_start, byte_at_the_start, nothing_is_left};
use hanji_trust::{Card, DeviceId, Purpose, Signature, SigningKey, text_for};

pub const MILLISECONDS_OF_AN_OPENING: u64 = 10_000;
pub const MOST_UNPROVEN_OPENINGS: usize = 8;

const OPEN: u8 = 0;
const NOT_LET_IN: u8 = 1;
const NOT_A_MEMBER: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProvenAnswer {
    Open,
    NotLetIn,
    NotAMember,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct KnownRequest {
    request: Request,
    card: Card,
}

impl KnownRequest {
    #[must_use]
    pub fn of(request: Request, card: &Card) -> Option<Self> {
        (request.call.asking == card.identity()).then(|| Self {
            request,
            card: card.clone(),
        })
    }
}

struct Opening {
    call: Call,
    key_of_the_other: SigningKey,
    began_at: u64,
    line: Line,
}

pub struct Openings {
    own: DeviceId,
    secret: ChannelSecret,
    unproven: Vec<Opening>,
}

pub struct ProvenOpening {
    call: Call,
    line: Line,
}

#[must_use]
pub fn refusal_of_another_version(number: ChannelNumber) -> Vec<u8> {
    let refusal = EarlyRefusal::VersionNotSupported {
        version_of_the_holder: VERSION,
    };
    Message::Refused(number, refusal).to_bytes()
}

impl Openings {
    #[must_use]
    pub const fn at(own: DeviceId, secret: ChannelSecret) -> Self {
        Self {
            own,
            secret,
            unproven: Vec::new(),
        }
    }

    #[must_use]
    pub const fn count_of_unproven(&self) -> usize {
        self.unproven.len()
    }

    pub fn tick(&mut self, now: u64) {
        self.unproven
            .retain(|opening| now < opening.began_at.saturating_add(MILLISECONDS_OF_AN_OPENING));
    }

    #[must_use]
    pub fn gives_one_up_at(&self) -> Option<u64> {
        self.unproven
            .iter()
            .map(|opening| opening.began_at.saturating_add(MILLISECONDS_OF_AN_OPENING))
            .min()
    }

    pub fn take_a_request(&mut self, known: &KnownRequest, now: u64) -> Option<Vec<u8>> {
        self.tick(now);
        let call = known.request.call;
        if call.answering != self.own {
            return None;
        }
        let is_of_one_of_them = |opening: &Opening| opening.call.asking == call.asking;
        if self.unproven.len() >= MOST_UNPROVEN_OPENINGS
            && !self.unproven.iter().any(is_of_one_of_them)
        {
            return Some(Message::Refused(call.number, EarlyRefusal::TooManyOpenings).to_bytes());
        }
        let (line, content) = self.answered(known).ok()??;
        let began_at = self
            .unproven
            .iter()
            .find(|opening| opening.call == call)
            .map_or(now, |opening| opening.began_at);
        self.unproven.retain(|opening| !is_of_one_of_them(opening));
        self.unproven.push(Opening {
            call,
            key_of_the_other: *known.card.keys().device(),
            began_at,
            line,
        });
        let answer = Message::Answer(Carried {
            number: call.number,
            content,
        });
        Some(answer.to_bytes())
    }

    fn answered(&self, known: &KnownRequest) -> Result<Option<(Line, Vec<u8>)>, Failure> {
        let keys = (&self.secret, known.card.keys().channel());
        let mut handshake = known.request.call.handshake(keys, Side::Answering)?;
        if !takes_the_message(&mut handshake, &known.request.handshake) {
            return Ok(None);
        }
        let answer = message_of(&mut handshake)?;
        Ok(Some((Line::after(handshake)?, answer)))
    }

    pub fn take_a_proof(&mut self, frame: &Carried, now: u64) -> Option<ProvenOpening> {
        self.tick(now);
        let place = self
            .unproven
            .iter()
            .position(|opening| opening.call.number == frame.number)?;
        let mut opening = self.unproven.swap_remove(place);
        let plain = opening.line.open(&frame.content)?;
        let Ok(Frame::Proof(proof)) = Frame::read(&plain) else {
            return None;
        };
        let signature = Signature::from_bytes(proof.try_into().ok()?);
        let text = text_for(Purpose::AskingEndOfAChannel, opening.line.handshake_hash());
        opening
            .key_of_the_other
            .signed(&text, &signature)
            .then_some(ProvenOpening {
                call: opening.call,
                line: opening.line,
            })
    }

    #[must_use]
    pub fn holds(&self, number: ChannelNumber) -> bool {
        self.unproven
            .iter()
            .any(|opening| opening.call.number == number)
    }
}

impl ProvenOpening {
    #[must_use]
    pub const fn call(&self) -> &Call {
        &self.call
    }

    #[must_use]
    pub fn text_to_sign(&self) -> Vec<u8> {
        text_for(Purpose::AnsweringEndOfAChannel, self.line.handshake_hash())
    }

    fn answer(&mut self, answer: ProvenAnswer, signature: &Signature) -> Result<Vec<u8>, Failure> {
        let answer = match answer {
            ProvenAnswer::Open => OPEN,
            ProvenAnswer::NotLetIn => NOT_LET_IN,
            ProvenAnswer::NotAMember => NOT_A_MEMBER,
        };
        let proof = [signature.bytes().as_slice(), &[answer]].concat();
        let message = Message::Frame(Carried {
            number: self.call.number,
            content: self.line.seal(&Frame::Proof(proof).to_bytes())?,
        });
        Ok(message.to_bytes())
    }

    pub fn open(mut self, signature: &Signature, now: u64) -> Result<(Channel, Vec<u8>), Failure> {
        let message = self.answer(ProvenAnswer::Open, signature)?;
        let channel = Channel::opened(self.line, (self.call, Side::Answering), now);
        Ok((channel, message))
    }

    pub fn refuse_as_not_let_in(mut self, signature: &Signature) -> Result<Vec<u8>, Failure> {
        self.answer(ProvenAnswer::NotLetIn, signature)
    }

    pub fn refuse_as_not_a_member(mut self, signature: &Signature) -> Result<Vec<u8>, Failure> {
        self.answer(ProvenAnswer::NotAMember, signature)
    }
}

pub fn answer_in(plain: &[u8], line: &Line, key: &SigningKey) -> Option<ProvenAnswer> {
    let Ok(Frame::Proof(proof)) = Frame::read(plain) else {
        return None;
    };
    let (signature, rest) = array_at_the_start(&proof).ok()?;
    let (answer, rest) = byte_at_the_start(rest).ok()?;
    nothing_is_left(rest).ok()?;
    let text = text_for(Purpose::AnsweringEndOfAChannel, line.handshake_hash());
    if !key.signed(&text, &Signature::from_bytes(signature)) {
        return None;
    }
    match answer {
        OPEN => Some(ProvenAnswer::Open),
        NOT_LET_IN => Some(ProvenAnswer::NotLetIn),
        NOT_A_MEMBER => Some(ProvenAnswer::NotAMember),
        _ => None,
    }
}
