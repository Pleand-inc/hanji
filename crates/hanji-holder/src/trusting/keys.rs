use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use hanji_channel::ChannelSecret;
use hanji_trust::bytes::{
    Unreadable, array_at_the_start, byte_at_the_start, counted_at_the_start, nothing_is_left,
    with_its_length,
};
use hanji_trust::{Keys, SigningKey};

use crate::enclave::{self, Enclave, KeyKind};
use crate::records::{Disk, SystemDisk, trust_folder_in};

const FORM: u8 = 1;

#[must_use]
pub fn keys_in(folder: &Path) -> PathBuf {
    trust_folder_in(folder).join("keys")
}

pub struct OwnKeys {
    pub secret: ChannelSecret,
    pub public: Keys,
    pub wrapped_device_key: Vec<u8>,
    pub wrapped_approval_key: Vec<u8>,
}

#[derive(Debug)]
pub enum NotRead {
    Refused(io::Error),
    Unreadable(Unreadable),
}

#[derive(Debug)]
pub enum NotMade {
    NoSecureEnclave,
    ByTheEnclave(enclave::Failure),
    NoChannelKey(hanji_channel::Failure),
    Unreadable(Unreadable),
    NotWritten(io::Error),
}

#[derive(Debug)]
pub enum KeysStand {
    OnTheirComputer,
    OfAnotherComputer,
    NotKnown(enclave::Failure),
}

impl fmt::Debug for OwnKeys {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OwnKeys")
            .field("public", &self.public)
            .finish_non_exhaustive()
    }
}

impl fmt::Display for NotRead {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(cause) => write!(formatter, "the keys were not read: {cause}"),
            Self::Unreadable(cause) => write!(formatter, "the file of the keys {cause}"),
        }
    }
}

impl fmt::Display for NotMade {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSecureEnclave => formatter.write_str("no secure enclave"),
            Self::ByTheEnclave(cause) => write!(formatter, "{cause}"),
            Self::NoChannelKey(cause) => write!(formatter, "no channel key was made: {cause}"),
            Self::Unreadable(cause) => write!(formatter, "a key that was made {cause}"),
            Self::NotWritten(cause) => write!(formatter, "the keys were not written: {cause}"),
        }
    }
}

impl From<enclave::Failure> for NotMade {
    fn from(failure: enclave::Failure) -> Self {
        if matches!(failure, enclave::Failure::NoSecureEnclave) {
            Self::NoSecureEnclave
        } else {
            Self::ByTheEnclave(failure)
        }
    }
}

impl From<Unreadable> for NotMade {
    fn from(cause: Unreadable) -> Self {
        Self::Unreadable(cause)
    }
}

fn signing_key(enclave: &Enclave, wrapped: &[u8]) -> Result<SigningKey, NotMade> {
    Ok(SigningKey::from_bytes(enclave.public_key(wrapped)?)?)
}

fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut disk = SystemDisk;
    let beside = path.with_added_extension("new");
    disk.write(&beside, bytes)?;
    disk.synchronise(&beside)?;
    disk.rename(&beside, path)?;
    path.parent()
        .map_or(Ok(()), |folder| disk.synchronise(folder))
}

impl OwnKeys {
    pub fn read(bytes: &[u8]) -> Result<Self, Unreadable> {
        let (form, rest) = byte_at_the_start(bytes)?;
        if form != FORM {
            return Err(Unreadable::NotAValue(form));
        }
        let (secret, rest) = array_at_the_start(rest)?;
        let (public, rest) = Keys::at_the_start(rest)?;
        let (wrapped_device_key, rest) = counted_at_the_start(rest)?;
        let (wrapped_approval_key, rest) = counted_at_the_start(rest)?;
        nothing_is_left(rest)?;
        Ok(Self {
            secret: ChannelSecret::from_bytes(secret),
            public,
            wrapped_device_key: wrapped_device_key.to_vec(),
            wrapped_approval_key: wrapped_approval_key.to_vec(),
        })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, Unreadable> {
        Ok([
            [FORM].as_slice(),
            self.secret.bytes(),
            &self.public.to_bytes(),
            &with_its_length(&self.wrapped_device_key)?,
            &with_its_length(&self.wrapped_approval_key)?,
        ]
        .concat())
    }

    pub fn read_at(path: &Path) -> Result<Option<Self>, NotRead> {
        SystemDisk
            .read(path)
            .map_err(NotRead::Refused)?
            .map(|bytes| Self::read(&bytes))
            .transpose()
            .map_err(NotRead::Unreadable)
    }

    pub fn make(enclave: &Enclave, path: &Path) -> Result<Self, NotMade> {
        if !enclave.is_there()? {
            return Err(NotMade::NoSecureEnclave);
        }
        let wrapped_device_key = enclave.make_a_key(KeyKind::Device)?;
        let wrapped_approval_key = enclave.make_a_key(KeyKind::Approval)?;
        let (secret, channel) = ChannelSecret::make().map_err(NotMade::NoChannelKey)?;
        let public = Keys::new(
            signing_key(enclave, &wrapped_device_key)?,
            signing_key(enclave, &wrapped_approval_key)?,
            channel,
        )?;
        let made = Self {
            secret,
            public,
            wrapped_device_key,
            wrapped_approval_key,
        };
        write_whole(path, &made.to_bytes()?).map_err(NotMade::NotWritten)?;
        Ok(made)
    }

    #[must_use]
    pub fn stand_with(&self, enclave: &Enclave) -> KeysStand {
        match enclave.public_key(&self.wrapped_device_key) {
            Ok(key) if key == *self.public.device().bytes() => KeysStand::OnTheirComputer,
            Ok(_) | Err(enclave::Failure::NotRestored(_) | enclave::Failure::NoSecureEnclave) => {
                KeysStand::OfAnotherComputer
            }
            Err(failure) => KeysStand::NotKnown(failure),
        }
    }
}
