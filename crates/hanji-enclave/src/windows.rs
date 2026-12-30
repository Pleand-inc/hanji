mod hello;
mod question;
mod tpm;

use crate::hardware::{BYTES_OF_A_DIGEST, BYTES_OF_A_SIGNATURE, DeviceKey, Failure, Hardware};

#[derive(Clone, Copy, Debug)]
pub struct HardwareOfWindows;

impl Hardware for HardwareOfWindows {
    fn can_ask_a_person(&mut self) -> bool {
        hello::is_set_up()
    }

    fn make_a_device_key(&mut self) -> Result<DeviceKey, Failure> {
        tpm::make_a_key()
    }

    fn device_key(&mut self, reference: &[u8]) -> Result<DeviceKey, Failure> {
        tpm::key(reference)
    }

    fn sign_with_a_device_key(
        &mut self,
        reference: &[u8],
        digest: &[u8; BYTES_OF_A_DIGEST],
    ) -> Result<[u8; BYTES_OF_A_SIGNATURE], Failure> {
        tpm::sign(reference, digest)
    }

    fn make_sure_of_the_key_of_a_person(&mut self) -> Result<(), Failure> {
        question::in_front(hello::make_sure_of_the_key)
    }

    fn sign_as_a_person(&mut self, challenge: &[u8]) -> Result<Vec<u8>, Failure> {
        question::in_front(|| hello::sign(challenge))
    }
}
