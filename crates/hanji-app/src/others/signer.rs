use std::fmt;
use std::path::Path;

use hanji_holder::enclave::{self, Enclave, Question};
use hanji_holder::trusting::{NotRead, OwnKeys, keys_in};
use hanji_system::{Aside, Failure};
use hanji_trust::{DeviceId, Signature};

const NAME_OF_THE_THREAD: &str = "hanji-signing";

pub type Signed = Result<Signature, enclave::Failure>;
pub type SignedTwice = Result<(Signature, Signature), enclave::Failure>;

#[derive(Debug)]
pub enum NoSigner {
    NoKeys,
    NotRead(NotRead),
}

impl fmt::Display for NoSigner {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoKeys => formatter.write_str("this computer has no keys"),
            Self::NotRead(cause) => write!(formatter, "{cause}"),
        }
    }
}

#[derive(Debug)]
pub struct Signer {
    enclave: Enclave,
    pub keys: OwnKeys,
}

impl Signer {
    pub fn in_the_folder((folder, enclave): (&Path, &Enclave)) -> Result<Self, NoSigner> {
        let keys = OwnKeys::read_at(&keys_in(folder))
            .map_err(NoSigner::NotRead)?
            .ok_or(NoSigner::NoKeys)?;
        Ok(Self {
            enclave: enclave.clone(),
            keys,
        })
    }

    #[must_use]
    pub fn device(&self) -> DeviceId {
        self.keys.public.identity()
    }

    pub fn sign(&self, text: Vec<u8>) -> Result<Aside<Signed>, Failure> {
        let enclave = self.enclave.clone();
        let key = self.keys.wrapped_device_key.clone();
        Aside::begin(NAME_OF_THE_THREAD, move || {
            enclave.sign(&key, &text).map(Signature::from_bytes)
        })
    }

    pub fn sign_after_asking(&self, question: Question) -> Result<Aside<Signed>, Failure> {
        let enclave = self.enclave.clone();
        let key = self.keys.wrapped_approval_key.clone();
        Aside::begin(NAME_OF_THE_THREAD, move || {
            enclave
                .sign_after_asking(&key, &question)
                .map(Signature::from_bytes)
        })
    }

    pub fn sign_with_both(
        &self,
        for_the_device_key: Vec<u8>,
        for_the_approval_key: Question,
    ) -> Result<Aside<SignedTwice>, Failure> {
        let enclave = self.enclave.clone();
        let device = self.keys.wrapped_device_key.clone();
        let approval = self.keys.wrapped_approval_key.clone();
        Aside::begin(NAME_OF_THE_THREAD, move || {
            let by_the_device = enclave.sign(&device, &for_the_device_key)?;
            let by_the_approval = enclave.sign_after_asking(&approval, &for_the_approval_key)?;
            Ok((
                Signature::from_bytes(by_the_device),
                Signature::from_bytes(by_the_approval),
            ))
        })
    }
}
