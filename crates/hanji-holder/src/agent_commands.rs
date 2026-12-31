mod home_folder;

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fmt;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::thread;
use std::time::Duration;

use hanji_protocol::numbers::RequestNumber;
use hanji_protocol::viewer::{FromViewer, Prompt, Secret, Session, Tell};
use serde::Deserialize;
use serde::de::{Error, IgnoredAny};

use crate::programs::AGENT_SECRET;
use crate::serving::tell_for_an_agent;
use crate::tabs::{what_is_kept_of, what_is_sent_of_the_folder};

pub use home_folder::HomeFolder;

pub const REPORT: &str = "report";
pub const TELL: &str = "tell";
const LONGEST_COMMAND: Duration = Duration::from_secs(8);
const REQUEST: RequestNumber = RequestNumber(1);
const ASKED: &str = "asked";
const PLACE: &str = "place";
const SOURCES_OF_A_CONVERSATION_THAT_HOLDS_NOTHING_YET: [&str; 2] = ["startup", "clear"];

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum AgentCommand {
    Report(HomeFolder),
    Tell,
}

#[derive(Debug)]
pub enum Failure {
    NoSecret,
    NoThread(io::Error),
    NotInTime(RecvTimeoutError),
    InputNotRead(io::Error),
    NoSession(serde_json::Error),
    NoTexts(serde_json::Error),
    NotTold(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSecret => write!(
                formatter,
                "{AGENT_SECRET} is not set, so no agent of hanji asks for this"
            ),
            Self::NoThread(cause) => write!(formatter, "no thread was begun: {cause}"),
            Self::NotInTime(cause) => write!(formatter, "it was not done in time: {cause}"),
            Self::InputNotRead(cause) => write!(formatter, "the input was not read: {cause}"),
            Self::NoSession(cause) => write!(formatter, "the input names no session: {cause}"),
            Self::NoTexts(cause) => write!(formatter, "the input holds no texts: {cause}"),
            Self::NotTold(cause) => write!(formatter, "the holder did not take it: {cause}"),
        }
    }
}

#[derive(Deserialize)]
struct InputOfAHook {
    session_id: String,
    prompt: Option<String>,
    cwd: Option<String>,
    source: Option<String>,
}

impl InputOfAHook {
    fn tells_of_a_conversation_that_holds_nothing_yet(&self) -> bool {
        self.prompt.is_none()
            && self.source.as_deref().is_some_and(|source| {
                SOURCES_OF_A_CONVERSATION_THAT_HOLDS_NOTHING_YET.contains(&source)
            })
    }

    fn last_prompt(self, home: &HomeFolder) -> Option<Prompt> {
        if self.tells_of_a_conversation_that_holds_nothing_yet() {
            return None;
        }
        let Some(text) = self.prompt else {
            return Some(Prompt {
                text: String::new(),
                folder: None,
            });
        };
        Some(Prompt {
            text: what_is_kept_of(&text),
            folder: self.cwd.map(|folder| what_is_reported_of(folder, home)),
        })
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Part {
    Text(String),
    Other(IgnoredAny),
}

fn parts_of_the_object(input: &[u8]) -> serde_json::Result<BTreeMap<String, Part>> {
    serde_json::from_slice(input)
}

fn text_named(name: &str, parts: &BTreeMap<String, Part>) -> serde_json::Result<Option<String>> {
    match parts.get(name) {
        None => Ok(None),
        Some(Part::Text(text)) => Ok(Some(what_is_kept_of(text))),
        Some(Part::Other(IgnoredAny)) => {
            Err(serde_json::Error::custom(format_args!("{name} is no text")))
        }
    }
}

fn what_is_reported_of(folder: String, home: &HomeFolder) -> String {
    match home.in_place_of(&folder) {
        Some(of_the_user) => of_the_user.to_owned(),
        None => what_is_sent_of_the_folder(folder),
    }
}

fn session_in(
    input: &[u8],
    (secret, home): (Secret, &HomeFolder),
) -> serde_json::Result<FromViewer> {
    parts_of_the_object(input)?;
    let input: InputOfAHook = serde_json::from_slice(input)?;
    Ok(FromViewer::Session(Session {
        request: REQUEST,
        secret,
        session: input.session_id.clone(),
        prompt: input.last_prompt(home),
    }))
}

fn texts_in(input: &[u8], secret: Secret) -> serde_json::Result<FromViewer> {
    let parts = parts_of_the_object(input)?;
    Ok(FromViewer::Tell(Tell {
        request: REQUEST,
        secret,
        asked: text_named(ASKED, &parts)?,
        place: text_named(PLACE, &parts)?,
    }))
}

impl AgentCommand {
    const fn word(&self) -> &'static str {
        match self {
            Self::Report(_) => REPORT,
            Self::Tell => TELL,
        }
    }

    fn tells_what_the_input_holds(&self, secret: Secret, socket: &Path) -> Result<(), Failure> {
        let mut input = Vec::new();
        io::stdin()
            .read_to_end(&mut input)
            .map_err(Failure::InputNotRead)?;
        let message = match self {
            Self::Report(home) => session_in(&input, (secret, home)).map_err(Failure::NoSession),
            Self::Tell => texts_in(&input, secret).map_err(Failure::NoTexts),
        }?;
        tell_for_an_agent(socket, &message).map_err(Failure::NotTold)
    }

    pub fn run(self, secret: Option<&OsStr>, socket: PathBuf) -> Result<(), Failure> {
        let secret = secret.and_then(OsStr::to_str).ok_or(Failure::NoSecret)?;
        let secret = Secret::new(secret.to_owned());
        let (ends, ended) = channel();
        thread::Builder::new()
            .name(self.word().to_owned())
            .spawn(move || ends.send(self.tells_what_the_input_holds(secret, &socket)))
            .map_err(Failure::NoThread)?;
        ended
            .recv_timeout(LONGEST_COMMAND)
            .map_err(Failure::NotInTime)?
    }
}
