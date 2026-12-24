use crate::bytes::{Unreadable, array_at_the_start};
use crate::texts::{Purpose, digest_for};
use p256::ecdsa::VerifyingKey;
use p256::ecdsa::signature::Verifier;

pub const BYTES_OF_A_SIGNING_KEY: usize = 65;
pub const BYTES_OF_A_CHANNEL_KEY: usize = 32;
pub const BYTES_OF_A_SIGNATURE: usize = 64;
pub const BYTES_OF_AN_IDENTITY: usize = 32;

const VALUES_OF_TWENTY_DIGITS: u128 = 100_000_000_000_000_000_000;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct DeviceId([u8; BYTES_OF_AN_IDENTITY]);

impl DeviceId {
    #[must_use]
    pub const fn from_bytes(bytes: [u8; BYTES_OF_AN_IDENTITY]) -> Self {
        Self(bytes)
    }

    #[must_use]
    pub const fn bytes(&self) -> &[u8; BYTES_OF_AN_IDENTITY] {
        &self.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Signature([u8; BYTES_OF_A_SIGNATURE]);

impl Signature {
    #[must_use]
    pub const fn from_bytes(bytes: [u8; BYTES_OF_A_SIGNATURE]) -> Self {
        Self(bytes)
    }

    #[must_use]
    pub const fn bytes(&self) -> &[u8; BYTES_OF_A_SIGNATURE] {
        &self.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SigningKey([u8; BYTES_OF_A_SIGNING_KEY]);

impl SigningKey {
    pub fn from_bytes(bytes: [u8; BYTES_OF_A_SIGNING_KEY]) -> Result<Self, Unreadable> {
        VerifyingKey::from_sec1_bytes(&bytes).map_err(Unreadable::NotAKey)?;
        Ok(Self(bytes))
    }

    #[must_use]
    pub const fn bytes(&self) -> &[u8; BYTES_OF_A_SIGNING_KEY] {
        &self.0
    }

    #[must_use]
    pub fn signed(&self, text: &[u8], signature: &Signature) -> bool {
        match (
            VerifyingKey::from_sec1_bytes(&self.0),
            p256::ecdsa::Signature::from_slice(&signature.0),
        ) {
            (Ok(key), Ok(signature)) => key.verify(text, &signature).is_ok(),
            (Err(_), _) | (_, Err(_)) => false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ChannelKey([u8; BYTES_OF_A_CHANNEL_KEY]);

impl ChannelKey {
    #[must_use]
    pub const fn from_bytes(bytes: [u8; BYTES_OF_A_CHANNEL_KEY]) -> Self {
        Self(bytes)
    }

    #[must_use]
    pub const fn bytes(&self) -> &[u8; BYTES_OF_A_CHANNEL_KEY] {
        &self.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Keys {
    device: SigningKey,
    approval: SigningKey,
    channel: ChannelKey,
}

impl Keys {
    pub fn new(
        device: SigningKey,
        approval: SigningKey,
        channel: ChannelKey,
    ) -> Result<Self, Unreadable> {
        if device == approval {
            return Err(Unreadable::OneKeyForTwoUses);
        }
        Ok(Self {
            device,
            approval,
            channel,
        })
    }

    pub fn at_the_start(bytes: &[u8]) -> Result<(Self, &[u8]), Unreadable> {
        let (device, rest) = array_at_the_start(bytes)?;
        let (approval, rest) = array_at_the_start(rest)?;
        let (channel, rest) = array_at_the_start(rest)?;
        let keys = Self::new(
            SigningKey::from_bytes(device)?,
            SigningKey::from_bytes(approval)?,
            ChannelKey::from_bytes(channel),
        )?;
        Ok((keys, rest))
    }

    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        [
            self.device.0.as_slice(),
            self.approval.0.as_slice(),
            self.channel.0.as_slice(),
        ]
        .concat()
    }

    #[must_use]
    pub const fn device(&self) -> &SigningKey {
        &self.device
    }

    #[must_use]
    pub const fn approval(&self) -> &SigningKey {
        &self.approval
    }

    #[must_use]
    pub const fn channel(&self) -> &ChannelKey {
        &self.channel
    }

    #[must_use]
    pub fn identity(&self) -> DeviceId {
        DeviceId(digest_for(Purpose::IdentityOfADevice, &self.to_bytes()))
    }

    #[must_use]
    pub fn digits(&self) -> String {
        let digest = digest_for(Purpose::DigitsOfADevice, &self.to_bytes());
        let number = digest.iter().fold(0, |remainder, byte| {
            (remainder * 256 + u128::from(*byte)) % VALUES_OF_TWENTY_DIGITS
        });
        in_parts_of_four(&format!("{number:020}"))
    }

    #[must_use]
    pub fn shares_a_key_with(&self, other: &Self) -> bool {
        let mine = [self.device, self.approval];
        mine.contains(&other.device)
            || mine.contains(&other.approval)
            || self.channel == other.channel
    }
}

#[must_use]
pub fn in_parts_of_four(digits: &str) -> String {
    let mut parts = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && place % 4 == 0 {
            parts.push(' ');
        }
        parts.push(digit);
    }
    parts
}
