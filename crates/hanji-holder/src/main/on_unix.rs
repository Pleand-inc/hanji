use std::env;
use std::fmt;
use std::io::{self, Write};
use std::os::fd::AsFd;

use hanji_engine::terminal::Terminal;
use hanji_holder::carrier::NetworkWatch;
use hanji_holder::enclave::Enclave;
use hanji_holder::programs::Person;
use hanji_holder::programs::helper::{self, Step};
use hanji_holder::records::SystemDisk;
use hanji_holder::serving::{
    Holder, Reach, Settings, TAKE_OVER, TRIAL, tell_the_holder, try_the_state,
};
use hanji_protocol::versions::SPOKEN;

use crate::{Failure, settings_in};

pub const LOG_IN_A_FOLDER_THAT_WAS_NAMED: &str = "holder.log";
pub const CAFFEINATE: &str = "/usr/bin/caffeinate";
pub const PS: Option<&str> = Some("/bin/ps");
const PROGRAM_OF_THE_ENCLAVE: &str = "hanji-enclave";

pub enum OwnFailure {
    NoProgram(io::Error),
    NoAnswer(io::Error),
    Helper(helper::Failure),
}

impl fmt::Display for OwnFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoProgram(cause) => write!(formatter, "the program was not found: {cause}"),
            Self::NoAnswer(cause) => write!(formatter, "the trial gave no answer: {cause}"),
            Self::Helper(cause) => write!(formatter, "{cause}"),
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
    let words = env::args_os().skip(2).collect::<Vec<_>>();
    match word {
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
