use hanji_protocol::relay::RelayHost;
use serde::{Deserialize, Serialize};

use crate::records::form::{Unreadable, is_of_the_form};

const PRESENT_FORM: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Written {
    form: u32,
    relay: Option<RelayHost>,
}

pub(crate) fn relay_in(bytes: &[u8]) -> Result<Option<RelayHost>, Unreadable> {
    is_of_the_form(PRESENT_FORM, bytes)?;
    serde_json::from_slice(bytes)
        .map(|written: Written| written.relay)
        .map_err(Unreadable::NotRecords)
}

pub(crate) fn bytes_of_the_relay(relay: Option<RelayHost>) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec_pretty(&Written {
        form: PRESENT_FORM,
        relay,
    })
}
