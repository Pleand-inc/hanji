use hanji_trust::DeviceId;
use hanji_trust::bytes::{Unreadable, array_at_the_start, nothing_is_left};

pub const MOST_BYTES_OF_AN_ENVELOPE: usize = 65_599;

const TO_A_MEMBER: u16 = 1;
const FROM_A_MEMBER: u16 = 2;
const NOT_CONNECTED: u16 = 3;
const STATEMENTS: u16 = 4;
const PING: u16 = 5;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Envelope {
    ToAMember(DeviceId, Vec<u8>),
    FromAMember(DeviceId, Vec<u8>),
    NotConnected(DeviceId),
    Statements(Vec<u8>),
    Ping(Vec<u8>),
}

impl Envelope {
    pub fn read(bytes: &[u8]) -> Result<Self, Unreadable> {
        if bytes.len() > MOST_BYTES_OF_AN_ENVELOPE {
            return Err(Unreadable::TooLong);
        }
        let (kind, rest) = array_at_the_start(bytes)?;
        match u16::from_be_bytes(kind) {
            TO_A_MEMBER => {
                let (device, content) = array_at_the_start(rest)?;
                Ok(Self::ToAMember(
                    DeviceId::from_bytes(device),
                    content.to_vec(),
                ))
            }
            FROM_A_MEMBER => {
                let (device, content) = array_at_the_start(rest)?;
                Ok(Self::FromAMember(
                    DeviceId::from_bytes(device),
                    content.to_vec(),
                ))
            }
            NOT_CONNECTED => {
                let (device, rest) = array_at_the_start(rest)?;
                nothing_is_left(rest)?;
                Ok(Self::NotConnected(DeviceId::from_bytes(device)))
            }
            STATEMENTS => Ok(Self::Statements(rest.to_vec())),
            PING => Ok(Self::Ping(rest.to_vec())),
            other => {
                let [_, low] = other.to_be_bytes();
                Err(Unreadable::NotAValue(low))
            }
        }
    }

    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::ToAMember(device, content) => [
                TO_A_MEMBER.to_be_bytes().as_slice(),
                device.bytes(),
                content,
            ]
            .concat(),
            Self::FromAMember(device, content) => [
                FROM_A_MEMBER.to_be_bytes().as_slice(),
                device.bytes(),
                content,
            ]
            .concat(),
            Self::NotConnected(device) => {
                [NOT_CONNECTED.to_be_bytes().as_slice(), device.bytes()].concat()
            }
            Self::Statements(content) => [STATEMENTS.to_be_bytes().as_slice(), content].concat(),
            Self::Ping(content) => [PING.to_be_bytes().as_slice(), content].concat(),
        }
    }
}
