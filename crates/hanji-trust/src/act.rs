use crate::bytes::{Unreadable, array_at_the_start, byte_at_the_start, nothing_is_left};
use crate::keys::{DeviceId, Signature, SigningKey};
use crate::statement::{ActNumber, Statement};
use crate::texts::{Purpose, digest_of, text_for};
use std::fmt;

const STATEMENT: u8 = 1;
const JOIN: u8 = 2;
const LET_IN: u8 = 3;
const TURN_ON: u8 = 4;
const TURN_OFF: u8 = 5;
const TAKE_OFF: u8 = 6;
const END_CHANNEL: u8 = 7;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Widening {
    Join(Vec<u8>),
    LetIn(DeviceId),
    TurnOn,
}

impl Widening {
    const fn kind(&self) -> u8 {
        match self {
            Self::Join(_) => JOIN,
            Self::LetIn(_) => LET_IN,
            Self::TurnOn => TURN_ON,
        }
    }

    fn content(&self) -> &[u8] {
        match self {
            Self::Join(record) => record,
            Self::LetIn(device) => device.bytes(),
            Self::TurnOn => &[],
        }
    }

    #[must_use]
    pub fn text(&self, number: ActNumber) -> Vec<u8> {
        text_for(
            Purpose::Act,
            &[
                [self.kind()].as_slice(),
                number.bytes(),
                &digest_of(self.content()),
            ]
            .concat(),
        )
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SignedAct {
    pub widening: Widening,
    pub number: ActNumber,
    pub signature: Signature,
}

impl SignedAct {
    #[must_use]
    pub fn is_signed_by(&self, approval_key: &SigningKey) -> bool {
        approval_key.signed(&self.widening.text(self.number), &self.signature)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Narrowing {
    TurnOff,
    TakeOff(DeviceId),
    EndChannel(DeviceId),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Act {
    State(Box<Statement>),
    Widen(SignedAct),
    Narrow(Narrowing),
}

impl Act {
    pub fn read(bytes: &[u8]) -> Result<Self, Unreadable> {
        let (kind, rest) = byte_at_the_start(bytes)?;
        match kind {
            STATEMENT => Ok(Self::State(Box::new(Statement::read(rest)?))),
            JOIN | LET_IN | TURN_ON => Ok(Self::Widen(signed_act_in(kind, rest)?)),
            TURN_OFF => {
                nothing_is_left(rest)?;
                Ok(Self::Narrow(Narrowing::TurnOff))
            }
            TAKE_OFF => Ok(Self::Narrow(Narrowing::TakeOff(whole_device_in(rest)?))),
            END_CHANNEL => Ok(Self::Narrow(Narrowing::EndChannel(whole_device_in(rest)?))),
            other => Err(Unreadable::NotAValue(other)),
        }
    }

    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::State(statement) => [vec![STATEMENT], statement.to_bytes()].concat(),
            Self::Widen(act) => bytes_of_a_signed_act(act),
            Self::Narrow(Narrowing::TurnOff) => vec![TURN_OFF],
            Self::Narrow(Narrowing::TakeOff(device)) => {
                [[TAKE_OFF].as_slice(), device.bytes()].concat()
            }
            Self::Narrow(Narrowing::EndChannel(device)) => {
                [[END_CHANNEL].as_slice(), device.bytes()].concat()
            }
        }
    }

    #[must_use]
    pub fn number(&self) -> Option<ActNumber> {
        match self {
            Self::State(statement) => Some(statement.number()),
            Self::Widen(act) => Some(act.number),
            Self::Narrow(_) => None,
        }
    }
}

pub fn bytes_of_a_signed_act(act: &SignedAct) -> Vec<u8> {
    [
        [act.widening.kind()].as_slice(),
        act.number.bytes(),
        act.signature.bytes(),
        act.widening.content(),
    ]
    .concat()
}

fn signed_act_in(kind: u8, bytes: &[u8]) -> Result<SignedAct, Unreadable> {
    let (number, rest) = array_at_the_start(bytes)?;
    let (signature, content) = array_at_the_start(rest)?;
    let widening = match kind {
        JOIN => Widening::Join(content.to_vec()),
        LET_IN => Widening::LetIn(whole_device_in(content)?),
        TURN_ON => {
            nothing_is_left(content)?;
            Widening::TurnOn
        }
        other => return Err(Unreadable::NotAValue(other)),
    };
    Ok(SignedAct {
        widening,
        number: ActNumber::from_bytes(number),
        signature: Signature::from_bytes(signature),
    })
}

fn whole_device_in(bytes: &[u8]) -> Result<DeviceId, Unreadable> {
    let (device, rest) = array_at_the_start(bytes)?;
    nothing_is_left(rest)?;
    Ok(DeviceId::from_bytes(device))
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Refusal {
    NotSigned,
    NumberNotValid,
    NotAllowedToSign,
    NotAMember,
    RecordNotValid,
    AlreadyInAGroup,
    DeviceWasRemoved,
    NameNotAllowed,
    GroupIsFull,
    RecordIsFull,
    NotSaved,
}

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotSigned => "not signed",
            Self::NumberNotValid => "number not valid",
            Self::NotAllowedToSign => "not allowed to sign",
            Self::NotAMember => "not a member",
            Self::RecordNotValid => "record not valid",
            Self::AlreadyInAGroup => "already in a group",
            Self::DeviceWasRemoved => "device was removed",
            Self::NameNotAllowed => "name not allowed",
            Self::GroupIsFull => "group is full",
            Self::RecordIsFull => "record is full",
            Self::NotSaved => "not saved",
        })
    }
}
