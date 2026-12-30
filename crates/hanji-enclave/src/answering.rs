use sha2::{Digest, Sha256};

use crate::approval::{ApprovalKey, BYTES_OF_A_CHALLENGE};
use crate::hardware::{BYTES_OF_A_POINT, Failure, Hardware};
use crate::request::{KindOfKey, Request};
use crate::wrapped::Wrapped;

const UNCOMPRESSED: u8 = 4;
const YES: u8 = 1;
const NO: u8 = 0;

fn restored(wrapped: &[u8]) -> Result<Wrapped, Failure> {
    Wrapped::read(wrapped)
        .ok_or_else(|| Failure::NotRestored("it was not wrapped by this program".to_owned()))
}

fn public_key_at(point: &[u8; BYTES_OF_A_POINT]) -> Vec<u8> {
    [[UNCOMPRESSED].as_slice(), point].concat()
}

fn new_challenge() -> Result<[u8; BYTES_OF_A_CHALLENGE], Failure> {
    let mut challenge = [0; BYTES_OF_A_CHALLENGE];
    getrandom::fill(&mut challenge).map_err(|cause| Failure::NotMade(cause.to_string()))?;
    Ok(challenge)
}

fn make_an_approval_key(hardware: &mut impl Hardware) -> Result<Wrapped, Failure> {
    let challenge = new_challenge()?;
    hardware.make_sure_of_the_key_of_a_person()?;
    let signature = hardware.sign_as_a_person(&challenge)?;
    let point = ApprovalKey::from_the_signature_of_a_person(&signature)?.point()?;
    Ok(Wrapped::Approval { challenge, point })
}

fn make_a_key(hardware: &mut impl Hardware, kind: KindOfKey) -> Result<Vec<u8>, Failure> {
    let made = match kind {
        KindOfKey::SignsAlone => Wrapped::Device {
            reference: hardware.make_a_device_key()?.reference,
        },
        KindOfKey::AsksForAPerson => make_an_approval_key(hardware)?,
    };
    Ok(made.to_bytes())
}

fn public_key(hardware: &mut impl Hardware, wrapped: &[u8]) -> Result<Vec<u8>, Failure> {
    let point = match restored(wrapped)? {
        Wrapped::Device { reference } => hardware.device_key(&reference)?.point,
        Wrapped::Approval { point, .. } => point,
    };
    Ok(public_key_at(&point))
}

fn sign(hardware: &mut impl Hardware, wrapped: &[u8], message: &[u8]) -> Result<Vec<u8>, Failure> {
    match restored(wrapped)? {
        Wrapped::Device { reference } => hardware
            .sign_with_a_device_key(&reference, &Sha256::digest(message).into())
            .map(Vec::from),
        Wrapped::Approval { challenge, point } => {
            let signature = hardware.sign_as_a_person(&challenge)?;
            let key = ApprovalKey::from_the_signature_of_a_person(&signature)?;
            if key.point()? == point {
                Ok(key.sign(message).to_vec())
            } else {
                Err(Failure::NotRestored(
                    "Windows Hello gave another key than the one that was made".to_owned(),
                ))
            }
        }
    }
}

pub fn answer(hardware: &mut impl Hardware, request: &Request) -> Result<Vec<u8>, Failure> {
    match request {
        Request::MakeAKey(kind) => {
            if hardware.can_ask_a_person() {
                make_a_key(hardware, *kind)
            } else {
                Err(Failure::NobodyCanBeAsked)
            }
        }
        Request::GivePublicKey { of } => public_key(hardware, of),
        Request::Sign { with, message } | Request::SignAfterAsking { with, message } => {
            sign(hardware, with, message)
        }
        Request::TellWhetherKeysCanBeHeld => {
            Ok(vec![if hardware.can_ask_a_person() { YES } else { NO }])
        }
    }
}
