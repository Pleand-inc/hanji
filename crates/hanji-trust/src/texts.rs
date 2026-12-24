use sha2::{Digest, Sha256};

pub const BYTES_OF_A_DIGEST: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Purpose {
    IdentityOfADevice,
    DigitsOfADevice,
    Statement,
    Act,
    ChallengeOfTheRelay,
    DeviceKeyInAPairing,
    ApprovalKeyInAPairing,
    ApprovingEndOfAPairing,
    JoiningEndOfAPairing,
    HandshakeOfAPairing,
    HandshakeOfAChannel,
    AskingEndOfAChannel,
    AnsweringEndOfAChannel,
}

fn label_of(purpose: Purpose) -> &'static [u8] {
    match purpose {
        Purpose::IdentityOfADevice => b"hanji 1 identity of a device\0",
        Purpose::DigitsOfADevice => b"hanji 1 digits of a device\0",
        Purpose::Statement => b"hanji 1 statement\0",
        Purpose::Act => b"hanji 1 act\0",
        Purpose::ChallengeOfTheRelay => b"hanji 1 challenge of the relay\0",
        Purpose::DeviceKeyInAPairing => b"hanji 1 device key in a pairing\0",
        Purpose::ApprovalKeyInAPairing => b"hanji 1 approval key in a pairing\0",
        Purpose::ApprovingEndOfAPairing => b"hanji 1 approving end of a pairing\0",
        Purpose::JoiningEndOfAPairing => b"hanji 1 joining end of a pairing\0",
        Purpose::HandshakeOfAPairing => b"hanji 1 handshake of a pairing\0",
        Purpose::HandshakeOfAChannel => b"hanji 1 handshake of a channel\0",
        Purpose::AskingEndOfAChannel => b"hanji 1 asking end of a channel\0",
        Purpose::AnsweringEndOfAChannel => b"hanji 1 answering end of a channel\0",
    }
}

#[must_use]
pub fn text_for(purpose: Purpose, content: &[u8]) -> Vec<u8> {
    [label_of(purpose), content].concat()
}

#[must_use]
pub fn digest_for(purpose: Purpose, content: &[u8]) -> [u8; BYTES_OF_A_DIGEST] {
    digest_of(&text_for(purpose, content))
}

#[must_use]
pub fn digest_of(bytes: &[u8]) -> [u8; BYTES_OF_A_DIGEST] {
    Sha256::digest(bytes).into()
}
