use std::env;
use std::ffi::OsString;
use std::fmt;
use std::io;
use std::os::fd::AsFd;
use std::path::{self, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use hanji_engine::terminal::Terminal;
use hanji_holder::agent_commands::{self, AgentCommand};
use hanji_holder::carrier::NetworkWatch;
use hanji_holder::enclave::Enclave;
use hanji_holder::log::log_in;
use hanji_holder::programs::helper::{self, Step};
use hanji_holder::programs::{AGENT_SECRET, Person};
use hanji_holder::records::SystemDisk;
use hanji_holder::send_text::{self, SEND_TEXT, send_the_input};
use hanji_holder::serving::{
    self, Holder, Limits, Reach, Settings, TAKE_OVER, TRIAL, socket_for_viewers_in,
    tell_the_holder, try_the_state,
};
use hanji_protocol::versions::SPOKEN;
use hanji_system::User;
use hanji_system::places::folder_of_hanji_in;

const VERSION: &str = "--version";
const FOLDER: &str = "--folder";
const SESSION: &str = "--session";
const ENDS_WITH_ITS_INPUT: &str = "--ends-with-its-input";
const COMMIT_OF_A_BUILD_WITHOUT_ONE: &str = "unbuilt";
const CAFFEINATE: &str = "/usr/bin/caffeinate";
const PS: &str = "/bin/ps";
const LOG_IN_A_FOLDER_THAT_WAS_NAMED: &str = "holder.log";
const PROGRAM_OF_THE_ENCLAVE: &str = "hanji-enclave";

enum Failure {
    UnknownWord(OsString),
    FolderNotNamed,
    SessionNotNamed,
    NoPerson(hanji_system::Failure),
    NoProgram(io::Error),
    NoAnswer(io::Error),
    Helper(helper::Failure),
    Holder(serving::Failure),
    Agent(agent_commands::Failure),
    Text(send_text::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownWord(word) => write!(formatter, "{} is no word", word.display()),
            Self::FolderNotNamed => write!(formatter, "{FOLDER} names no folder"),
            Self::SessionNotNamed => write!(formatter, "no {SESSION} names a session"),
            Self::NoPerson(cause) => write!(formatter, "the user was not found: {cause}"),
            Self::NoProgram(cause) => write!(formatter, "the program was not found: {cause}"),
            Self::NoAnswer(cause) => write!(formatter, "the trial gave no answer: {cause}"),
            Self::Helper(cause) => write!(formatter, "{cause}"),
            Self::Holder(cause) => write!(formatter, "{cause}"),
            Self::Agent(cause) => write!(formatter, "nothing was told: {cause}"),
            Self::Text(cause) => write!(formatter, "{cause}"),
        }
    }
}

#[derive(Default)]
struct Wishes {
    folder: Option<PathBuf>,
    ends_with_its_input: bool,
}

impl Wishes {
    fn in_words(mut words: impl Iterator<Item = OsString>) -> Result<Self, Failure> {
        let mut wishes = Self::default();
        while let Some(word) = words.next() {
            match word.to_str() {
                Some(FOLDER) => {
                    let folder = words.next().ok_or(Failure::FolderNotNamed)?;
                    wishes.folder = Some(folder.into());
                }
                Some(ENDS_WITH_ITS_INPUT) => wishes.ends_with_its_input = true,
                Some(_) | None => return Err(Failure::UnknownWord(word)),
            }
        }
        Ok(wishes)
    }
}

fn main() -> ExitCode {
    let first = env::args_os().nth(1);
    let word = first.as_deref().and_then(|word| word.to_str());
    let done = if word == Some(VERSION) {
        println!("{}", line_of_the_version());
        Ok(())
    } else if let Some(step) = word.and_then(Step::named) {
        Err(Failure::Helper(helper::take(
            step,
            Person::of_the_user_database,
            |report| tell_the_holder(report, SPOKEN),
        )))
    } else if let Some(command) = word.and_then(AgentCommand::named) {
        run_for_an_agent(command)
    } else if word == Some(SEND_TEXT) {
        send_a_text(env::args_os().skip(2).collect())
    } else if word == Some(TRIAL) {
        tell_whether_the_state_is_read().map_err(Failure::NoAnswer)
    } else if word == Some(TAKE_OVER) {
        settings_in(env::args_os().skip(2).collect())
            .and_then(take_over)
            .and_then(serve)
    } else {
        settings_in(env::args_os().skip(1).collect())
            .and_then(|settings| Holder::begin(settings, SystemDisk).map_err(Failure::Holder))
            .and_then(serve)
    };
    match done {
        Ok(()) | Err(Failure::Holder(serving::Failure::AnotherHolderRuns)) => ExitCode::SUCCESS,
        Err(failure) => {
            say(&failure);
            ExitCode::FAILURE
        }
    }
}

fn line_of_the_version() -> String {
    let version = env!("CARGO_PKG_VERSION");
    let commit = option_env!("HANJI_COMMIT").unwrap_or(COMMIT_OF_A_BUILD_WITHOUT_ONE);
    format!("hanji-holder {version} {commit}")
}

fn say(failure: &Failure) {
    use std::io::Write;
    writeln!(io::stderr(), "hanji-holder: {failure}").unwrap_or_else(drop);
}

fn tell_whether_the_state_is_read() -> io::Result<()> {
    use std::io::Write;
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
        .map_err(Failure::Agent)
}

fn session_taken_out_of(words: &mut Vec<OsString>) -> Result<OsString, Failure> {
    let place = words
        .iter()
        .position(|word| word == SESSION)
        .ok_or(Failure::SessionNotNamed)?;
    let mut behind_it = words.split_off(place).into_iter().skip(1);
    let session = behind_it.next().ok_or(Failure::SessionNotNamed)?;
    words.extend(behind_it);
    Ok(session)
}

fn send_a_text(mut words: Vec<OsString>) -> Result<(), Failure> {
    let began = Instant::now();
    let session = session_taken_out_of(&mut words)?;
    let socket = socket_named_in(words.into_iter())?;
    send_the_input(&session, &socket, began).map_err(Failure::Text)
}

fn enclave_beside_this_program() -> Result<Enclave, Failure> {
    let program = env::current_exe().map_err(Failure::NoProgram)?;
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

fn serve(mut holder: Holder<Terminal>) -> Result<(), Failure> {
    match Reach::over(option_env!("HANJI_RELAY"), enclave_beside_this_program()?) {
        Ok(reach) => {
            holder.reaches_others_by(reach);
            holder.watches_the_network(NetworkWatch::begin());
        }
        Err(cause) => holder.reaches_nobody(&cause),
    }
    holder.serve().map_err(Failure::Holder)
}

fn settings_in(words: Vec<OsString>) -> Result<Settings, Failure> {
    let wishes = Wishes::in_words(words.iter().cloned())?;
    let person = Person::of_the_user_database().map_err(Failure::NoPerson)?;
    let log = wishes.folder.as_ref().map_or_else(
        || log_in(&person.home),
        |folder| folder.join(LOG_IN_A_FOLDER_THAT_WAS_NAMED),
    );
    Ok(Settings {
        user: User::of_this_program(),
        folder: wishes
            .folder
            .unwrap_or_else(|| folder_of_hanji_in(&person.home)),
        home: person.home,
        log,
        helper: env::current_exe()
            .and_then(path::absolute)
            .map_err(Failure::NoProgram)?,
        environment: env::vars_os().collect(),
        caffeinate: CAFFEINATE.into(),
        ps: PS.into(),
        spoken: SPOKEN,
        limits: Limits::default(),
        clock: Instant::now,
        ends_with_its_input: wishes.ends_with_its_input,
        words,
    })
}
