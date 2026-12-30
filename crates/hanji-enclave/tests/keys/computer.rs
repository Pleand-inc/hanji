#![cfg(test)]

use hanji_enclave::answering::answer;
use hanji_enclave::hardware::{DeviceKey, Failure, Hardware};
use hanji_enclave::request::Request;
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::signature::hazmat::PrehashSigner;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};

pub struct Computer {
    pub asks_people: bool,
    pub person_confirms: bool,
    pub secret_of_the_person: u8,
    pub questions: u32,
    made: u8,
}

fn device_key_at(reference: &[u8]) -> Result<SigningKey, Failure> {
    if reference.starts_with(b"key ") {
        Ok(SigningKey::from_slice(&Sha256::digest(reference)).unwrap())
    } else {
        Err(Failure::NotRestored("there is no such key".to_owned()))
    }
}

fn point_of(key: &SigningKey) -> [u8; 64] {
    key.verifying_key().to_sec1_point(false).as_bytes()[1..]
        .try_into()
        .unwrap()
}

impl Computer {
    pub fn of_a_person_who_confirms() -> Self {
        Self {
            asks_people: true,
            person_confirms: true,
            secret_of_the_person: 1,
            questions: 0,
            made: 0,
        }
    }

    pub fn answers(&mut self, request: &Request) -> Vec<u8> {
        answer(self, request).unwrap()
    }

    pub fn refuses(&mut self, request: &Request) -> Failure {
        answer(self, request).unwrap_err()
    }

    fn asks(&mut self) -> Result<(), Failure> {
        self.questions += 1;
        if self.person_confirms {
            Ok(())
        } else {
            Err(Failure::NotConfirmed)
        }
    }
}

impl Hardware for Computer {
    fn can_ask_a_person(&mut self) -> bool {
        self.asks_people
    }

    fn make_a_device_key(&mut self) -> Result<DeviceKey, Failure> {
        self.made += 1;
        self.device_key(&[b"key ".as_slice(), &[self.made]].concat())
    }

    fn device_key(&mut self, reference: &[u8]) -> Result<DeviceKey, Failure> {
        Ok(DeviceKey {
            reference: reference.to_vec(),
            point: point_of(&device_key_at(reference)?),
        })
    }

    fn sign_with_a_device_key(
        &mut self,
        reference: &[u8],
        digest: &[u8; 32],
    ) -> Result<[u8; 64], Failure> {
        let signature: Signature = device_key_at(reference)?.sign_prehash(digest).unwrap();
        Ok(signature.to_bytes().into())
    }

    fn make_sure_of_the_key_of_a_person(&mut self) -> Result<(), Failure> {
        self.asks()
    }

    fn sign_as_a_person(&mut self, challenge: &[u8]) -> Result<Vec<u8>, Failure> {
        self.asks()?;
        let secret = [self.secret_of_the_person];
        Ok(Sha256::digest([secret.as_slice(), challenge].concat()).to_vec())
    }
}

pub fn has_signed(public_key: &[u8], message: &[u8], signature: &[u8]) -> bool {
    let signature = Signature::from_slice(signature).unwrap();
    VerifyingKey::from_sec1_bytes(public_key)
        .unwrap()
        .verify(message, &signature)
        .is_ok()
}
