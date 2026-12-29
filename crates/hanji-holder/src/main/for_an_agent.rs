use std::env;
use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Instant;

use hanji_holder::agent_commands::{self, AgentCommand, HomeFolder, REPORT, TELL};
use hanji_holder::programs::{AGENT_SECRET, Person};
use hanji_holder::send_text::{self, SEND_TEXT, send_the_input};
use hanji_holder::serving::socket_for_viewers_in;
use hanji_system::places::folder_of_hanji_in;

use crate::{Failure, Wishes};

const SESSION: &str = "--session";
const HOME: &str = "--home";

pub enum NotDone {
    SessionNotNamed,
    HomeNotNamed,
    Agent(agent_commands::Failure),
    Text(send_text::Failure),
}

impl fmt::Display for NotDone {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SessionNotNamed => write!(formatter, "no {SESSION} names a session"),
            Self::HomeNotNamed => write!(formatter, "{HOME} names no folder"),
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
    let command = match word {
        REPORT => report,
        TELL => tell,
        SEND_TEXT => send_a_text,
        _ => return None,
    };
    Some(command(env::args_os().skip(2).collect()))
}

fn home_of_the_user() -> Result<PathBuf, Failure> {
    Person::of_the_user_database()
        .map(|person| person.home)
        .map_err(Failure::NoPerson)
}

fn socket_named_in(words: Vec<OsString>, home: &Path) -> Result<PathBuf, Failure> {
    let wishes = Wishes::in_words(words.into_iter())?;
    let folder = wishes.folder.unwrap_or_else(|| folder_of_hanji_in(home));
    Ok(socket_for_viewers_in(&folder))
}

fn word_taken_out_of(
    words: &mut Vec<OsString>,
    (option, nothing_follows): (&str, NotDone),
) -> Result<Option<OsString>, NotDone> {
    let Some(place) = words.iter().position(|word| word == option) else {
        return Ok(None);
    };
    let mut behind_it = words.split_off(place).into_iter().skip(1);
    let word = behind_it.next().ok_or(nothing_follows)?;
    words.extend(behind_it);
    Ok(Some(word))
}

fn run_for_an_agent(command: AgentCommand, socket: PathBuf) -> Result<(), Failure> {
    command
        .run(env::var_os(AGENT_SECRET).as_deref(), socket)
        .map_err(|cause| NotDone::Agent(cause).into())
}

fn report(mut words: Vec<OsString>) -> Result<(), Failure> {
    let of_the_shell = word_taken_out_of(&mut words, (HOME, NotDone::HomeNotNamed))?;
    let of_the_user = home_of_the_user()?;
    let socket = socket_named_in(words, &of_the_user)?;
    let home = HomeFolder::of_the_user_and_the_shell(of_the_user, of_the_shell.map(PathBuf::from));
    run_for_an_agent(AgentCommand::Report(home), socket)
}

fn tell(words: Vec<OsString>) -> Result<(), Failure> {
    let socket = socket_named_in(words, &home_of_the_user()?)?;
    run_for_an_agent(AgentCommand::Tell, socket)
}

fn send_a_text(mut words: Vec<OsString>) -> Result<(), Failure> {
    let began = Instant::now();
    let session = word_taken_out_of(&mut words, (SESSION, NotDone::SessionNotNamed))?
        .ok_or(NotDone::SessionNotNamed)?;
    let socket = socket_named_in(words, &home_of_the_user()?)?;
    send_the_input(&session, &socket, began).map_err(|cause| NotDone::Text(cause).into())
}
