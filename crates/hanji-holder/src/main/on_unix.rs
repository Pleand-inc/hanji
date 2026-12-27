use std::env;
use std::ffi::OsString;
use std::fmt;
use std::io::{self, Write};
use std::os::fd::AsFd;
use std::path::{self, PathBuf};
use std::time::Instant;

use hanji_engine::terminal::Terminal;
use hanji_holder::agent_commands::{self, AgentCommand};
use hanji_holder::carrier::NetworkWatch;
use hanji_holder::enclave::Enclave;
use hanji_holder::programs::helper::{self, Step};
use hanji_holder::programs::{AGENT_SECRET, Person};
use hanji_holder::records::SystemDisk;
use hanji_holder::send_text::{self, SEND_TEXT, send_the_input};
use hanji_holder::serving::{
    Holder, Reach, Settings, TAKE_OVER, TRIAL, socket_for_viewers_in, tell_the_holder,
    try_the_state,
};
use hanji_protocol::versions::SPOKEN;
use hanji_system::places::folder_of_hanji_in;

use crate::{Failure, Wishes, settings_in};

pub const LOG_IN_A_FOLDER_THAT_WAS_NAMED: &str = "holder.log";
pub const CAFFEINATE: &str = "/usr/bin/caffeinate";
pub const PS: Option<&str> = Some("/bin/ps");
const SESSION: &str = "--session";
const PROGRAM_OF_THE_ENCLAVE: &str = "hanji-enclave";

pub enum OwnFailure {
    SessionNotNamed,
    NoProgram(io::Error),
    NoAnswer(io::Error),
    Helper(helper::Failure),
    Agent(agent_commands::Failure),
    Text(send_text::Failure),
}

impl fmt::Display for OwnFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SessionNotNamed => write!(formatter, "no {SESSION} names a session"),
            Self::NoProgram(cause) => write!(formatter, "the program was not found: {cause}"),
            Self::NoAnswer(cause) => write!(formatter, "the trial gave no answer: {cause}"),
            Self::Helper(cause) => write!(formatter, "{cause}"),
            Self::Agent(cause) => write!(formatter, "nothing was told: {cause}"),
            Self::Text(cause) => write!(formatter, "{cause}"),
        }
    }
}

impl From<OwnFailure> for Failure {
    fn from(failure: OwnFailure) -> Self {
        Self::OfThisSystem(failure)
    }
}

pub fn done_for(word: &str) -> Option<Result<(), Failure>> {
    if let Some(step) = Step::named(word) {
        let failure = helper::take(step, Person::of_the_user_database, |report| {
            tell_the_holder(report, SPOKEN)
        });
        return Some(Err(OwnFailure::Helper(failure).into()));
    }
    if let Some(command) = AgentCommand::named(word) {
        return Some(run_for_an_agent(command));
    }
    let words = env::args_os().skip(2).collect::<Vec<_>>();
    match word {
        SEND_TEXT => Some(send_a_text(words)),
        TRIAL => Some(
            tell_whether_the_state_is_read().map_err(|cause| OwnFailure::NoAnswer(cause).into()),
        ),
        TAKE_OVER => Some(settings_in(&words).and_then(take_over).and_then(serve)),
        _ => None,
    }
}

fn tell_whether_the_state_is_read() -> io::Result<()> {
    let state = io::stdin().as_fd().try_clone_to_owned()?;
    let answer = try_the_state::<Terminal>(state.into());
    writeln!(io::stdout(), "{}", answer.word())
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
        .map_err(|cause| OwnFailure::Agent(cause).into())
}

fn session_taken_out_of(words: &mut Vec<OsString>) -> Result<OsString, OwnFailure> {
    let place = words
        .iter()
        .position(|word| word == SESSION)
        .ok_or(OwnFailure::SessionNotNamed)?;
    let mut behind_it = words.split_off(place).into_iter().skip(1);
    let session = behind_it.next().ok_or(OwnFailure::SessionNotNamed)?;
    words.extend(behind_it);
    Ok(session)
}

fn send_a_text(mut words: Vec<OsString>) -> Result<(), Failure> {
    let began = Instant::now();
    let session = session_taken_out_of(&mut words)?;
    let socket = socket_named_in(words.into_iter())?;
    send_the_input(&session, &socket, began).map_err(|cause| OwnFailure::Text(cause).into())
}

pub fn path_of_this_program() -> Result<PathBuf, Failure> {
    env::current_exe()
        .and_then(path::absolute)
        .map_err(|cause| OwnFailure::NoProgram(cause).into())
}

fn enclave_beside_this_program() -> Result<Enclave, OwnFailure> {
    let program = env::current_exe().map_err(OwnFailure::NoProgram)?;
    Ok(Enclave::reached_by(
        program.with_file_name(PROGRAM_OF_THE_ENCLAVE),
    ))
}

fn take_over(settings: Settings) -> Result<Holder<Terminal>, Failure> {
    let replaced = enclave_beside_this_program()?.goes_to_the_next_version();
    let mut holder = Holder::take_over(settings, SystemDisk).map_err(Failure::Holder)?;
    if let Err(cause) = replaced {
        holder.keeps_the_enclave_that_is_there(&cause);
    }
    Ok(holder)
}

pub fn serve(mut holder: Holder<Terminal>) -> Result<(), Failure> {
    match Reach::over(option_env!("HANJI_RELAY"), enclave_beside_this_program()?) {
        Ok(reach) => {
            holder.reaches_others_by(reach);
            holder.watches_the_network(NetworkWatch::begin());
        }
        Err(cause) => holder.reaches_nobody(&cause),
    }
    holder.serve().map_err(Failure::Holder)
}
