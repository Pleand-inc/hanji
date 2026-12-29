use hanji_lisp::{Data, Kind};
use hanji_protocol::relay::RelayHost;

use crate::complaint::{Complaint, found};

pub const FORMS_OF_A_RELAY: &str = "the name of a host without a path or a port, such as \
                                    `relay.example.org`, alone or with `wss://` before it";

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NamedRelay {
    None,
    Is(RelayHost),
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
