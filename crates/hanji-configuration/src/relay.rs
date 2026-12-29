use hanji_lisp::{Data, Kind};

use crate::complaint::{Complaint, found};

const SCHEME: &str = "wss";
const AFTER_THE_SCHEME: &str = "://";
const MOST_LETTERS_OF_A_NAME: usize = 253;
const MOST_LETTERS_OF_A_PART: usize = 63;
pub const FORMS_OF_A_RELAY: &str = "the name of a host without a path or a port, such as \
                                    `relay.example.org`, alone or with `wss://` before it";

#[derive(Clone, Debug)]
pub struct RelayHost {
    written: String,
}

impl PartialEq for RelayHost {
    fn eq(&self, other: &Self) -> bool {
        self.written.eq_ignore_ascii_case(&other.written)
    }
}

impl Eq for RelayHost {}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NamedRelay {
    None,
    Is(RelayHost),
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

impl NamedRelay {
    #[must_use]
    pub fn host(&self) -> Option<RelayHost> {
        match self {
            Self::None => None,
            Self::Is(host) => Some(host.clone()),
        }
    }
}

pub fn relay_in(data: &Data) -> Result<NamedRelay, Complaint> {
    if *data == Data::Boolean(false) {
        return Ok(NamedRelay::None);
    }
    let (kind, host) = if let Data::Text(text) = data {
        (Kind::Value, RelayHost::named_by(text))
    } else {
        (Kind::Type, None)
    };
    host.map(NamedRelay::Is).ok_or_else(|| {
        Complaint::new(kind, "the relay is no name of a host")
            .expecting(format!("{FORMS_OF_A_RELAY}, or #f for none"))
            .finding(found(data))
    })
}
