use std::fmt;
use std::str::Utf8Error;

#[derive(Debug)]
pub enum Unreadable {
    TooLong,
    CutShort,
    LeftOver,
    NotAValue(u8),
    NotAKey(p256::ecdsa::Error),
    OneKeyForTwoUses,
    NotText(Utf8Error),
    NameOutOfBounds,
    CountOutOfBounds,
    SignerIsNotTheFounder,
}

impl fmt::Display for Unreadable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLong => formatter.write_str("longer than its bound"),
            Self::CutShort => formatter.write_str("ends before its last part"),
            Self::LeftOver => formatter.write_str("goes on after its last part"),
            Self::NotAValue(byte) => write!(formatter, "{byte} stands for nothing here"),
            Self::NotAKey(cause) => write!(formatter, "holds no public key: {cause}"),
            Self::OneKeyForTwoUses => {
                formatter.write_str("the device key and the approval key are one key")
            }
            Self::NotText(cause) => write!(formatter, "a name is no text: {cause}"),
            Self::NameOutOfBounds => formatter.write_str("a name is empty or too long"),
            Self::CountOutOfBounds => formatter.write_str("a list is empty or too long"),
            Self::SignerIsNotTheFounder => {
                formatter.write_str("another device than the founder signs the founding")
            }
        }
    }
}

pub fn array_at_the_start<const LENGTH: usize>(
    bytes: &[u8],
) -> Result<([u8; LENGTH], &[u8]), Unreadable> {
    let (first, rest) = bytes
        .split_first_chunk::<LENGTH>()
        .ok_or(Unreadable::CutShort)?;
    Ok((*first, rest))
}

pub fn byte_at_the_start(bytes: &[u8]) -> Result<(u8, &[u8]), Unreadable> {
    let ([byte], rest) = array_at_the_start::<1>(bytes)?;
    Ok((byte, rest))
}

pub fn yes_or_no_at_the_start(bytes: &[u8]) -> Result<(bool, &[u8]), Unreadable> {
    let (byte, rest) = byte_at_the_start(bytes)?;
    match byte {
        0 => Ok((false, rest)),
        1 => Ok((true, rest)),
        other => Err(Unreadable::NotAValue(other)),
    }
}

pub fn counted_at_the_start(bytes: &[u8]) -> Result<(&[u8], &[u8]), Unreadable> {
    let (length, rest) = array_at_the_start::<2>(bytes)?;
    rest.split_at_checked(usize::from(u16::from_be_bytes(length)))
        .ok_or(Unreadable::CutShort)
}

pub fn with_its_length(bytes: &[u8]) -> Result<Vec<u8>, Unreadable> {
    let Ok(length) = u16::try_from(bytes.len()) else {
        return Err(Unreadable::TooLong);
    };
    Ok([&length.to_be_bytes(), bytes].concat())
}

pub fn nothing_is_left(rest: &[u8]) -> Result<(), Unreadable> {
    if rest.is_empty() {
        Ok(())
    } else {
        Err(Unreadable::LeftOver)
    }
}
