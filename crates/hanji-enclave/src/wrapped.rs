use crate::approval::BYTES_OF_A_CHALLENGE;
use crate::hardware::BYTES_OF_A_POINT;

const OF_THE_DEVICE: u8 = 1;
const OF_AN_APPROVAL: u8 = 2;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Wrapped {
    Device {
        reference: Vec<u8>,
    },
    Approval {
        challenge: [u8; BYTES_OF_A_CHALLENGE],
        point: [u8; BYTES_OF_A_POINT],
    },
}

impl Wrapped {
    #[must_use]
    pub fn read(bytes: &[u8]) -> Option<Self> {
        let (kind, rest) = bytes.split_first()?;
        match *kind {
            OF_THE_DEVICE => Some(Self::Device {
                reference: rest.to_vec(),
            }),
            OF_AN_APPROVAL => {
                let (challenge, point) = rest.split_first_chunk()?;
                Some(Self::Approval {
                    challenge: *challenge,
                    point: point.try_into().ok()?,
                })
            }
            _ => None,
        }
    }

    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::Device { reference } => [[OF_THE_DEVICE].as_slice(), reference].concat(),
            Self::Approval { challenge, point } => {
                [[OF_AN_APPROVAL].as_slice(), challenge, point].concat()
            }
        }
    }
}
