use std::fmt;

use serde::{Deserialize, Serialize};

const SCHEME: &str = "wss";
const AFTER_THE_SCHEME: &str = "://";
const MOST_LETTERS_OF_A_NAME: usize = 253;
const MOST_LETTERS_OF_A_PART: usize = 63;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct RelayHost {
    written: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NotTheNameOfAHost;

impl fmt::Display for NotTheNameOfAHost {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the relay is no name of a host")
    }
}

impl PartialEq for RelayHost {
    fn eq(&self, other: &Self) -> bool {
        self.written.eq_ignore_ascii_case(&other.written)
    }
}

impl Eq for RelayHost {}

impl From<RelayHost> for String {
    fn from(host: RelayHost) -> Self {
        host.written
    }
}

impl TryFrom<String> for RelayHost {
    type Error = NotTheNameOfAHost;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::named_by(&text).ok_or(NotTheNameOfAHost)
    }
}

fn without_the_scheme(text: &str) -> &str {
    match text.split_once(AFTER_THE_SCHEME) {
        Some((scheme, host)) if scheme.eq_ignore_ascii_case(SCHEME) => host,
        Some(_) | None => text,
    }
}

fn is_a_part(part: &str) -> bool {
    let mut letters = part.bytes();
    (1..=MOST_LETTERS_OF_A_PART).contains(&part.len())
        && letters.all(|letter| letter.is_ascii_alphanumeric() || letter == b'-')
        && !part.starts_with('-')
        && !part.ends_with('-')
}

fn is_a_number(part: &str) -> bool {
    let of_base_16 = part.strip_prefix("0x").or_else(|| part.strip_prefix("0X"));
    match of_base_16 {
        Some(digits) => digits.bytes().all(|digit| digit.is_ascii_hexdigit()),
        None => part.bytes().all(|digit| digit.is_ascii_digit()),
    }
}

fn is_the_name_of_a_host(text: &str) -> bool {
    let last = text.rsplit('.').next();
    text.len() <= MOST_LETTERS_OF_A_NAME
        && text.split('.').all(is_a_part)
        && last.is_some_and(|last| !is_a_number(last))
}

impl RelayHost {
    #[must_use]
    pub fn named_by(text: &str) -> Option<Self> {
        let host = without_the_scheme(text);
        is_the_name_of_a_host(host).then(|| Self {
            written: host.to_owned(),
        })
    }

    #[must_use]
    pub fn as_written(&self) -> &str {
        &self.written
    }
}
