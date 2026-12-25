use std::collections::BTreeMap;

use serde::Deserialize;
use serde::de::IgnoredAny;

pub type Others = BTreeMap<String, Option<IgnoredAny>>;

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(untagged)]
pub enum Held<T> {
    Fits(T),
    Unfit(IgnoredAny),
    #[default]
    #[serde(skip)]
    Missing,
}

impl<T> Held<T> {
    #[must_use]
    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Fits(value) => Some(value),
            Self::Unfit(_) | Self::Missing => None,
        }
    }
}

impl<T> Held<Vec<T>> {
    #[must_use]
    pub fn items(&self) -> &[T] {
        self.value().map_or_default(Vec::as_slice)
    }
}
