use std::fmt;

pub const BYTES_OF_A_POINT: usize = 64;
pub const BYTES_OF_A_SIGNATURE: usize = 64;
pub const BYTES_OF_A_DIGEST: usize = 32;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DeviceKey {
    pub reference: Vec<u8>,
    pub point: [u8; BYTES_OF_A_POINT],
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Failure {
    NobodyCanBeAsked,
    NoTpm(String),
    NotMade(String),
    NotRestored(String),
    NotConfirmed,
    NotSigned(String),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NobodyCanBeAsked => {
                formatter.write_str("Windows Hello is not set up on this computer")
            }
            Self::NoTpm(cause) => write!(formatter, "this computer has no TPM: {cause}"),
            Self::NotMade(cause) => write!(formatter, "no key was made: {cause}"),
            Self::NotRestored(cause) => write!(formatter, "the key was not restored: {cause}"),
            Self::NotConfirmed => formatter.write_str("nobody confirmed the question"),
            Self::NotSigned(cause) => write!(formatter, "the key did not sign: {cause}"),
        }
    }
}

pub trait Hardware {
    fn can_ask_a_person(&mut self) -> bool;

    fn make_a_device_key(&mut self) -> Result<DeviceKey, Failure>;

    fn device_key(&mut self, reference: &[u8]) -> Result<DeviceKey, Failure>;

    fn sign_with_a_device_key(
        &mut self,
        reference: &[u8],
        digest: &[u8; BYTES_OF_A_DIGEST],
    ) -> Result<[u8; BYTES_OF_A_SIGNATURE], Failure>;

    fn make_sure_of_the_key_of_a_person(&mut self) -> Result<(), Failure>;

    fn sign_as_a_person(&mut self, challenge: &[u8]) -> Result<Vec<u8>, Failure>;
}
