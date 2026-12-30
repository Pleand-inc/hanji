use std::fmt;

const BYTES_OF_A_LENGTH: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KindOfKey {
    SignsAlone,
    AsksForAPerson,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Request {
    MakeAKey(KindOfKey),
    GivePublicKey { of: Vec<u8> },
    Sign { with: Vec<u8>, message: Vec<u8> },
    SignAfterAsking { with: Vec<u8>, message: Vec<u8> },
    TellWhetherKeysCanBeHeld,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NotUnderstood {
    Empty,
    UnknownKind(u8),
    EndsInsideAField,
    WrongNumberOfFields(usize),
    UnknownKindOfKey,
}

impl fmt::Display for NotUnderstood {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("the request is empty"),
            Self::UnknownKind(kind) => write!(formatter, "there is no request {kind}"),
            Self::EndsInsideAField => formatter.write_str("the request ends inside a field"),
            Self::WrongNumberOfFields(count) => {
                write!(formatter, "the request does not take {count} fields")
            }
            Self::UnknownKindOfKey => formatter.write_str("the kind of the key is neither 1 nor 2"),
        }
    }
}

fn first_field(bytes: &[u8]) -> Result<(&[u8], &[u8]), NotUnderstood> {
    let (length, rest) = bytes
        .split_first_chunk::<BYTES_OF_A_LENGTH>()
        .ok_or(NotUnderstood::EndsInsideAField)?;
    usize::try_from(u32::from_be_bytes(*length))
        .ok()
        .and_then(|length| rest.split_at_checked(length))
        .ok_or(NotUnderstood::EndsInsideAField)
}

fn fields(mut rest: &[u8]) -> Result<Vec<Vec<u8>>, NotUnderstood> {
    let mut found = Vec::new();
    while !rest.is_empty() {
        let (field, after) = first_field(rest)?;
        found.push(field.to_vec());
        rest = after;
    }
    Ok(found)
}

fn as_many_fields<const COUNT: usize>(rest: &[u8]) -> Result<[Vec<u8>; COUNT], NotUnderstood> {
    <[Vec<u8>; COUNT]>::try_from(fields(rest)?)
        .map_err(|found| NotUnderstood::WrongNumberOfFields(found.len()))
}

fn kind_of_key(field: &[u8]) -> Result<KindOfKey, NotUnderstood> {
    match field {
        [1] => Ok(KindOfKey::SignsAlone),
        [2] => Ok(KindOfKey::AsksForAPerson),
        _ => Err(NotUnderstood::UnknownKindOfKey),
    }
}

impl Request {
    pub fn read(bytes: &[u8]) -> Result<Self, NotUnderstood> {
        let (kind, rest) = bytes.split_first().ok_or(NotUnderstood::Empty)?;
        match kind {
            1 => {
                let [kind] = as_many_fields(rest)?;
                kind_of_key(&kind).map(Self::MakeAKey)
            }
            2 => {
                let [of] = as_many_fields(rest)?;
                Ok(Self::GivePublicKey { of })
            }
            3 => {
                let [with, message] = as_many_fields(rest)?;
                Ok(Self::Sign { with, message })
            }
            4 => {
                let [with, _reason, message] = as_many_fields(rest)?;
                Ok(Self::SignAfterAsking { with, message })
            }
            5 => {
                let [] = as_many_fields(rest)?;
                Ok(Self::TellWhetherKeysCanBeHeld)
            }
            unknown => Err(NotUnderstood::UnknownKind(*unknown)),
        }
    }
}
