use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use sha2::{Digest, Sha256};

use crate::hardware::{BYTES_OF_A_POINT, BYTES_OF_A_SIGNATURE, Failure};

pub const BYTES_OF_A_CHALLENGE: usize = 32;

const USE_OF_THE_DIGEST: &[u8] = b"hanji approval key 1";

pub struct ApprovalKey {
    key: SigningKey,
}

fn key_from(signature_of_a_person: &[u8], turn: u8) -> Option<SigningKey> {
    let digest = Sha256::new()
        .chain_update(USE_OF_THE_DIGEST)
        .chain_update([turn])
        .chain_update(signature_of_a_person)
        .finalize();
    SigningKey::from_slice(&digest).ok()
}

impl ApprovalKey {
    pub fn from_the_signature_of_a_person(signature: &[u8]) -> Result<Self, Failure> {
        (0..=u8::MAX)
            .find_map(|turn| key_from(signature, turn))
            .map(|key| Self { key })
            .ok_or_else(|| Failure::NotSigned("no key follows from the signature".to_owned()))
    }

    pub fn point(&self) -> Result<[u8; BYTES_OF_A_POINT], Failure> {
        self.key
            .verifying_key()
            .to_sec1_point(false)
            .as_bytes()
            .strip_prefix(&[4])
            .and_then(|point| point.try_into().ok())
            .ok_or_else(|| Failure::NotMade("the public key has another form".to_owned()))
    }

    #[must_use]
    pub fn sign(&self, message: &[u8]) -> [u8; BYTES_OF_A_SIGNATURE] {
        let signature: Signature = self.key.sign(message);
        signature.to_bytes().into()
    }
}
