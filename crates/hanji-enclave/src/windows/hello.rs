use windows::Security::Credentials::{
    KeyCredential, KeyCredentialCreationOption, KeyCredentialManager, KeyCredentialStatus,
};
use windows::Security::Cryptography::CryptographicBuffer;
use windows::core::{Array, Error, HSTRING};

use crate::hardware::Failure;

const NAME_OF_THE_KEY: &str = "hanji";

fn told_by(status: KeyCredentialStatus, otherwise: fn(String) -> Failure) -> Failure {
    match status {
        KeyCredentialStatus::UserCanceled | KeyCredentialStatus::UserPrefersPassword => {
            Failure::NotConfirmed
        }
        KeyCredentialStatus::SecurityDeviceLocked => {
            otherwise("Windows Hello is locked after too many tries".to_owned())
        }
        KeyCredentialStatus(status) => otherwise(format!("Windows Hello answered {status}")),
    }
}

pub fn is_set_up() -> bool {
    KeyCredentialManager::IsSupportedAsync()
        .and_then(|asked| asked.join())
        .unwrap_or(false)
}

pub fn make_sure_of_the_key() -> Result<(), Failure> {
    let name = HSTRING::from(NAME_OF_THE_KEY);
    let status =
        KeyCredentialManager::RequestCreateAsync(&name, KeyCredentialCreationOption::FailIfExists)
            .and_then(|asked| asked.join())
            .and_then(|made| made.Status())
            .map_err(|cause| Failure::NotMade(cause.to_string()))?;
    match status {
        KeyCredentialStatus::Success | KeyCredentialStatus::CredentialAlreadyExists => Ok(()),
        status => Err(told_by(status, Failure::NotMade)),
    }
}

fn not_signed(cause: &Error) -> Failure {
    Failure::NotSigned(cause.to_string())
}

fn key() -> Result<KeyCredential, Failure> {
    let found = KeyCredentialManager::OpenAsync(&HSTRING::from(NAME_OF_THE_KEY))
        .and_then(|asked| asked.join())
        .map_err(|cause| not_signed(&cause))?;
    match found.Status().map_err(|cause| not_signed(&cause))? {
        KeyCredentialStatus::Success => found.Credential().map_err(|cause| not_signed(&cause)),
        KeyCredentialStatus::NotFound => Err(Failure::NotRestored(
            "Windows Hello holds no key of hanji".to_owned(),
        )),
        status => Err(told_by(status, Failure::NotSigned)),
    }
}

pub fn sign(challenge: &[u8]) -> Result<Vec<u8>, Failure> {
    let key = key()?;
    let signed = CryptographicBuffer::CreateFromByteArray(challenge)
        .and_then(|challenge| key.RequestSignAsync(&challenge))
        .and_then(|asked| asked.join())
        .map_err(|cause| not_signed(&cause))?;
    match signed.Status().map_err(|cause| not_signed(&cause))? {
        KeyCredentialStatus::Success => {
            let mut signature = Array::new();
            signed
                .Result()
                .and_then(|bytes| CryptographicBuffer::CopyToByteArray(&bytes, &mut signature))
                .map_err(|cause| not_signed(&cause))?;
            Ok(signature.to_vec())
        }
        status => Err(told_by(status, Failure::NotSigned)),
    }
}
