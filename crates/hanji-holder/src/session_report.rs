use std::ffi::OsStr;
use std::fmt;
use std::io::{self, Read};
use std::path::Path;

use hanji_protocol::viewer::Secret;
use serde::Deserialize;

use crate::programs::AGENT_SECRET;
use crate::serving::tell_the_session;

pub const REPORT: &str = "report";

#[derive(Debug)]
pub enum Failure {
    NoSecret,
    InputNotRead(io::Error),
    NoSession(serde_json::Error),
    NotTold(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSecret => write!(
                formatter,
                "{AGENT_SECRET} is not set, so no agent of hanji asks for this"
            ),
            Self::InputNotRead(cause) => write!(formatter, "the input was not read: {cause}"),
            Self::NoSession(cause) => write!(formatter, "the input names no session: {cause}"),
            Self::NotTold(cause) => write!(formatter, "the holder did not take it: {cause}"),
        }
    }
}

#[derive(Deserialize)]
struct StartOfASession {
    session_id: String,
}

pub fn report_the_session(
    input: &mut impl Read,
    secret: Option<&OsStr>,
    socket: &Path,
) -> Result<(), Failure> {
    let secret = secret.and_then(OsStr::to_str);
    let secret = Secret::new(secret.ok_or(Failure::NoSecret)?.to_owned());
    let mut told = Vec::new();
    input
        .read_to_end(&mut told)
        .map_err(Failure::InputNotRead)?;
    let start: StartOfASession = serde_json::from_slice(&told).map_err(Failure::NoSession)?;
    tell_the_session(socket, (secret, start.session_id)).map_err(Failure::NotTold)
}
