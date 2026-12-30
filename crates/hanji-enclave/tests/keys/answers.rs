#![cfg(test)]

use hanji_enclave::answering::answer;
use hanji_enclave::hardware::Failure;
use hanji_enclave::request::Request;
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, VerifyingKey};

use crate::computer::Computer;

impl Computer {
    pub fn answers(&mut self, request: &Request) -> Vec<u8> {
        answer(self, request).unwrap()
    }

    pub fn refuses(&mut self, request: &Request) -> Failure {
        answer(self, request).unwrap_err()
    }
}

pub fn has_signed(public_key: &[u8], message: &[u8], signature: &[u8]) -> bool {
    let signature = Signature::from_slice(signature).unwrap();
    VerifyingKey::from_sec1_bytes(public_key)
        .unwrap()
        .verify(message, &signature)
        .is_ok()
}
