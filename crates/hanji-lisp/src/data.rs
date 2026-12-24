use crate::value::{Function, Object};

const BYTES_OF_A_NUMBER: usize = 8;

#[derive(Clone, PartialEq, Debug)]
pub enum Data {
    Boolean(bool),
    Integer(i64),
    Decimal(f64),
    Symbol(String),
    Text(String),
    List(Vec<Data>),
    Table(Vec<(String, Data)>),
    Object(Object),
    Function(Function),
    Refusal(String),
    Other(String),
}

impl Data {
    pub(crate) fn bytes_without_its_parts(&self) -> usize {
        match self {
            Self::Boolean(_)
            | Self::Integer(_)
            | Self::Decimal(_)
            | Self::Object(_)
            | Self::Function(_) => BYTES_OF_A_NUMBER,
            Self::Symbol(text) | Self::Text(text) | Self::Refusal(text) | Self::Other(text) => {
                text.len()
            }
            Self::List(items) => items.len() * size_of::<Self>(),
            Self::Table(entries) => entries
                .iter()
                .map(|(name, _)| name.len() + size_of::<Self>())
                .sum(),
        }
    }

    #[must_use]
    pub fn is_plain(&self) -> bool {
        match self {
            Self::Boolean(_)
            | Self::Integer(_)
            | Self::Decimal(_)
            | Self::Symbol(_)
            | Self::Text(_) => true,
            Self::List(items) => items.iter().all(Self::is_plain),
            Self::Table(entries) => entries.iter().all(|(_, value)| value.is_plain()),
            Self::Object(_) | Self::Function(_) | Self::Refusal(_) | Self::Other(_) => false,
        }
    }

    pub(crate) fn reason_inside(&self) -> Option<&str> {
        match self {
            Self::Refusal(reason) => Some(reason),
            Self::List(items) => items.iter().find_map(Self::reason_inside),
            Self::Table(entries) => entries.iter().find_map(|(_, value)| value.reason_inside()),
            Self::Boolean(_)
            | Self::Integer(_)
            | Self::Decimal(_)
            | Self::Symbol(_)
            | Self::Text(_)
            | Self::Object(_)
            | Self::Function(_)
            | Self::Other(_) => None,
        }
    }

    #[must_use]
    pub fn entry(&self, name: &str) -> Option<&Self> {
        let Self::Table(entries) = self else {
            return None;
        };
        entries
            .iter()
            .find(|(held, _)| held == name)
            .map(|(_, value)| value)
    }
}
