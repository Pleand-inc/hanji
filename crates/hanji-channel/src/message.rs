use crate::failure::Failure;
use crate::noise::{ChannelSecret, Side, handshake_of_a_channel};
use hanji_trust::bytes::{Unreadable, array_at_the_start, byte_at_the_start, nothing_is_left};
use hanji_trust::{ChannelKey, DeviceId, GroupId, Purpose, text_for};
use snow::HandshakeState;

pub const VERSION: u16 = 1;
pub const BYTES_OF_A_CHANNEL_NUMBER: usize = 16;

const REQUEST: u8 = 1;
const ANSWER: u8 = 2;
const FRAME: u8 = 3;
const REFUSED: u8 = 4;
const NOT_OPEN: u8 = 5;

const VERSION_NOT_SUPPORTED: u8 = 1;
const TOO_MANY_OPENINGS: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct ChannelNumber([u8; BYTES_OF_A_CHANNEL_NUMBER]);

impl ChannelNumber {
    #[must_use]
    pub const fn from_bytes(bytes: [u8; BYTES_OF_A_CHANNEL_NUMBER]) -> Self {
        Self(bytes)
    }

    #[must_use]
    pub const fn bytes(&self) -> &[u8; BYTES_OF_A_CHANNEL_NUMBER] {
        &self.0
    }

    pub fn draw() -> Result<Self, Failure> {
        let mut bytes = [0; BYTES_OF_A_CHANNEL_NUMBER];
        getrandom::fill(&mut bytes).map_err(Failure::NoRandomNumbers)?;
        Ok(Self(bytes))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Call {
    pub number: ChannelNumber,
    pub group: GroupId,
    pub asking: DeviceId,
    pub answering: DeviceId,
}

impl Call {
    fn to_bytes(self) -> Vec<u8> {
        [
            self.number.0.as_slice(),
            &VERSION.to_be_bytes(),
            self.group.bytes(),
            self.asking.bytes(),
            self.answering.bytes(),
        ]
        .concat()
    }

    pub(crate) fn handshake(
        self,
        keys: (&ChannelSecret, &ChannelKey),
        side: Side,
    ) -> Result<HandshakeState, Failure> {
        let prologue = text_for(Purpose::HandshakeOfAChannel, &self.to_bytes());
        handshake_of_a_channel(keys, &prologue, side)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Request {
    pub call: Call,
    pub handshake: Vec<u8>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Carried {
    pub number: ChannelNumber,
    pub content: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EarlyRefusal {
    VersionNotSupported { version_of_the_holder: u16 },
    TooManyOpenings,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Message {
    Request(Request),
    RequestOfAnotherVersion { number: ChannelNumber, version: u16 },
    Answer(Carried),
    Frame(Carried),
    Refused(ChannelNumber, EarlyRefusal),
    NotOpen(ChannelNumber),
}

impl Message {
    pub fn read(bytes: &[u8]) -> Result<Self, Unreadable> {
        let (kind, rest) = byte_at_the_start(bytes)?;
        let (number, content) = array_at_the_start(rest)?;
        let number = ChannelNumber(number);
        match kind {
            REQUEST => request_in(number, content),
            ANSWER => Ok(Self::Answer(Carried {
                number,
                content: content.to_vec(),
            })),
            FRAME => Ok(Self::Frame(Carried {
                number,
                content: content.to_vec(),
            })),
            REFUSED => Ok(Self::Refused(number, early_refusal_in(content)?)),
            NOT_OPEN => {
                nothing_is_left(content)?;
                Ok(Self::NotOpen(number))
            }
            other => Err(Unreadable::NotAValue(other)),
        }
    }

    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::Request(request) => [
                [REQUEST].as_slice(),
                &request.call.to_bytes(),
                &request.handshake,
            ]
            .concat(),
            Self::RequestOfAnotherVersion { number, version } => {
                [[REQUEST].as_slice(), &number.0, &version.to_be_bytes()].concat()
            }
            Self::Answer(carried) => bytes_of(ANSWER, carried),
            Self::Frame(carried) => bytes_of(FRAME, carried),
            Self::Refused(number, refusal) => [
                [REFUSED].as_slice(),
                &number.0,
                &bytes_of_a_refusal(*refusal),
            ]
            .concat(),
            Self::NotOpen(number) => [[NOT_OPEN].as_slice(), &number.0].concat(),
        }
    }

    #[must_use]
    pub const fn number(&self) -> ChannelNumber {
        match self {
            Self::Request(request) => request.call.number,
            Self::Answer(carried) | Self::Frame(carried) => carried.number,
            Self::RequestOfAnotherVersion { number, .. }
            | Self::Refused(number, _)
            | Self::NotOpen(number) => *number,
        }
    }
}

fn bytes_of(kind: u8, carried: &Carried) -> Vec<u8> {
    [[kind].as_slice(), &carried.number.0, &carried.content].concat()
}

fn bytes_of_a_refusal(refusal: EarlyRefusal) -> Vec<u8> {
    match refusal {
        EarlyRefusal::VersionNotSupported {
            version_of_the_holder,
        } => [
            [VERSION_NOT_SUPPORTED].as_slice(),
            &version_of_the_holder.to_be_bytes(),
        ]
        .concat(),
        EarlyRefusal::TooManyOpenings => vec![TOO_MANY_OPENINGS],
    }
}

fn early_refusal_in(content: &[u8]) -> Result<EarlyRefusal, Unreadable> {
    let (kind, rest) = byte_at_the_start(content)?;
    match kind {
        VERSION_NOT_SUPPORTED => {
            let (version, rest) = array_at_the_start(rest)?;
            nothing_is_left(rest)?;
            Ok(EarlyRefusal::VersionNotSupported {
                version_of_the_holder: u16::from_be_bytes(version),
            })
        }
        TOO_MANY_OPENINGS => {
            nothing_is_left(rest)?;
            Ok(EarlyRefusal::TooManyOpenings)
        }
        other => Err(Unreadable::NotAValue(other)),
    }
}

fn request_in(number: ChannelNumber, content: &[u8]) -> Result<Message, Unreadable> {
    let (version, rest) = array_at_the_start(content)?;
    let version = u16::from_be_bytes(version);
    if version != VERSION {
        return Ok(Message::RequestOfAnotherVersion { number, version });
    }
    let (group, rest) = array_at_the_start(rest)?;
    let (asking, rest) = array_at_the_start(rest)?;
    let (answering, handshake) = array_at_the_start(rest)?;
    Ok(Message::Request(Request {
        call: Call {
            number,
            group: GroupId::from_bytes(group),
            asking: DeviceId::from_bytes(asking),
            answering: DeviceId::from_bytes(answering),
        },
        handshake: handshake.to_vec(),
    }))
}
