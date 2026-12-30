use keygu::{Error, HardwareKey, Protection};

use crate::hardware::{BYTES_OF_A_DIGEST, BYTES_OF_A_SIGNATURE, DeviceKey, Failure};

const BYTES_OF_A_SEED: usize = 32;

fn opened(reference: &[u8]) -> Result<HardwareKey, Failure> {
    HardwareKey::open(Protection::Tpm, reference)
        .map_err(|cause| Failure::NotRestored(cause.to_string()))
}

fn told_of(key: &HardwareKey) -> DeviceKey {
    DeviceKey {
        reference: key.reference().to_vec(),
        point: *key.public_key(),
    }
}

pub fn make_a_key() -> Result<DeviceKey, Failure> {
    let mut seed = [0; BYTES_OF_A_SEED];
    getrandom::fill(&mut seed).map_err(|cause| Failure::NotMade(cause.to_string()))?;
    match HardwareKey::create(&seed) {
        Ok(key) => Ok(told_of(&key)),
        Err(Error::Unavailable(cause)) => Err(Failure::NoTpm(cause)),
        Err(cause) => Err(Failure::NotMade(cause.to_string())),
    }
}

pub fn key(reference: &[u8]) -> Result<DeviceKey, Failure> {
    opened(reference).map(|key| told_of(&key))
}

pub fn sign(
    reference: &[u8],
    digest: &[u8; BYTES_OF_A_DIGEST],
) -> Result<[u8; BYTES_OF_A_SIGNATURE], Failure> {
    opened(reference)?
        .sign_digest(digest)
        .map_err(|cause| Failure::NotSigned(cause.to_string()))
}
