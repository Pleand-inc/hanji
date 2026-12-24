use crate::bytes::{Unreadable, counted_at_the_start, with_its_length};
use crate::keys::{DeviceId, Keys};
use crate::names::MOST_BYTES_OF_A_NAME;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Card {
    keys: Keys,
    name: String,
    identity: DeviceId,
}

impl Card {
    pub fn new(keys: Keys, name: String) -> Result<Self, Unreadable> {
        if name.is_empty() || name.len() > MOST_BYTES_OF_A_NAME {
            return Err(Unreadable::NameOutOfBounds);
        }
        Ok(Self {
            identity: keys.identity(),
            keys,
            name,
        })
    }

    pub fn at_the_start(bytes: &[u8]) -> Result<(Self, &[u8]), Unreadable> {
        let (keys, rest) = Keys::at_the_start(bytes)?;
        let (name, rest) = text_at_the_start(rest)?;
        Ok((Self::new(keys, name)?, rest))
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, Unreadable> {
        Ok([self.keys.to_bytes(), with_its_length(self.name.as_bytes())?].concat())
    }

    #[must_use]
    pub const fn keys(&self) -> &Keys {
        &self.keys
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub const fn identity(&self) -> DeviceId {
        self.identity
    }
}

pub fn text_at_the_start(bytes: &[u8]) -> Result<(String, &[u8]), Unreadable> {
    let (text, rest) = counted_at_the_start(bytes)?;
    let text = std::str::from_utf8(text).map_err(Unreadable::NotText)?;
    Ok((text.to_owned(), rest))
}
