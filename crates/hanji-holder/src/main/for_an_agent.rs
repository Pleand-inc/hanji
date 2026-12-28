use std::env;
use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;
use std::time::Instant;

use hanji_holder::agent_commands::{self, AgentCommand};
use hanji_holder::programs::{AGENT_SECRET, Person};
use hanji_holder::send_text::{self, SEND_TEXT, send_the_input};
use hanji_holder::serving::socket_for_viewers_in;
use hanji_system::places::folder_of_hanji_in;

use crate::{Failure, Wishes};

const SESSION: &str = "--session";

pub enum NotDone {
    SessionNotNamed,
    Agent(agent_commands::Failure),
    Text(send_text::Failure),
}

impl fmt::Display for NotDone {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SessionNotNamed => write!(formatter, "no {SESSION} names a session"),
            Self::Agent(cause) => write!(formatter, "nothing was told: {cause}"),
            Self::Text(cause) => write!(formatter, "{cause}"),
        }
    }
}

impl From<NotDone> for Failure {
    fn from(failure: NotDone) -> Self {
        Self::OfAnAgent(failure)
    }
}

pub fn done_for(word: &str) -> Option<Result<(), Failure>> {
    if let Some(command) = AgentCommand::named(word) {
        return Some(run_for_an_agent(command));
    }
    (word == SEND_TEXT).then(|| send_a_text(env::args_os().skip(2).collect()))
}

fn socket_named_in(words: impl Iterator<Item = OsString>) -> Result<PathBuf, Failure> {
    let wishes = Wishes::in_words(words)?;
    let person = Person::of_the_user_database().map_err(Failure::NoPerson)?;
    let folder = wishes
        .folder
        .unwrap_or_else(|| folder_of_hanji_in(&person.home));
    Ok(socket_for_viewers_in(&folder))
}

fn run_for_an_agent(command: AgentCommand) -> Result<(), Failure> {
    let socket = socket_named_in(env::args_os().skip(2))?;
    command
        .run(env::var_os(AGENT_SECRET).as_deref(), socket)
        .map_err(|cause| NotDone::Agent(cause).into())
}

fn session_taken_out_of(words: &mut Vec<OsString>) -> Result<OsString, NotDone> {
    let place = words
        .iter()
        .position(|word| word == SESSION)
        .ok_or(NotDone::SessionNotNamed)?;
    let mut behind_it = words.split_off(place).into_iter().skip(1);
    let session = behind_it.next().ok_or(NotDone::SessionNotNamed)?;
    words.extend(behind_it);
    Ok(session)
}

fn send_a_text(mut words: Vec<OsString>) -> Result<(), Failure> {
    let began = Instant::now();
    let session = session_taken_out_of(&mut words)?;
    let socket = socket_named_in(words.into_iter())?;
    send_the_input(&session, &socket, began).map_err(|cause| NotDone::Text(cause).into())
}
