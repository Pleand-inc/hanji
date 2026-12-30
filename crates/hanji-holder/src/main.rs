#[path = "main/for_an_agent.rs"]
mod for_an_agent;
#[cfg(unix)]
#[path = "main/on_unix.rs"]
mod on_this_system;
#[cfg(windows)]
#[path = "main/on_windows.rs"]
mod on_this_system;

use std::env;
use std::ffi::OsString;
use std::fmt;
use std::io;
use std::path::{self, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use hanji_holder::enclave::Enclave;
use hanji_holder::log::log_in;
use hanji_holder::programs::Person;
use hanji_holder::records::SystemDisk;
use hanji_holder::serving::{self, Holder, Limits, Settings};
use hanji_protocol::versions::SPOKEN;
use hanji_system::User;
use hanji_system::places::folder_of_hanji_in;

const VERSION: &str = "--version";
const FOLDER: &str = "--folder";
const ENDS_WITH_ITS_INPUT: &str = "--ends-with-its-input";
const COMMIT_OF_A_BUILD_WITHOUT_ONE: &str = "unbuilt";

enum Failure {
    UnknownWord(OsString),
    FolderNotNamed,
    NoPerson(hanji_system::Failure),
    NoProgram(io::Error),
    Holder(serving::Failure),
    OfAnAgent(for_an_agent::NotDone),
    #[cfg(windows)]
    NoStartAtTheSignIn(hanji_system::Failure),
    #[cfg(unix)]
    OfThisSystem(on_this_system::OwnFailure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownWord(word) => write!(formatter, "{} is no word", word.display()),
            Self::FolderNotNamed => write!(formatter, "{FOLDER} names no folder"),
            Self::NoPerson(cause) => write!(formatter, "the user was not found: {cause}"),
            Self::NoProgram(cause) => write!(formatter, "the program was not found: {cause}"),
            Self::Holder(cause) => write!(formatter, "{cause}"),
            Self::OfAnAgent(cause) => write!(formatter, "{cause}"),
            #[cfg(windows)]
            Self::NoStartAtTheSignIn(cause) => {
                write!(
                    formatter,
                    "the start at the sign-in has no command: {cause}"
                )
            }
            #[cfg(unix)]
            Self::OfThisSystem(cause) => write!(formatter, "{cause}"),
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
    } else if let Some(done) = word.and_then(for_an_agent::done_for) {
        done
    } else if let Some(done) = word.and_then(on_this_system::done_for) {
        done
    } else {
        settings_in(&env::args_os().skip(1).collect::<Vec<_>>())
            .and_then(|settings| Holder::begin(settings, SystemDisk).map_err(Failure::Holder))
            .and_then(on_this_system::serve)
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Holder(serving::Failure::AnotherHolderRuns)) if cfg!(unix) => {
            ExitCode::SUCCESS
        }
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

fn path_of_this_program() -> Result<PathBuf, Failure> {
    env::current_exe()
        .and_then(path::absolute)
        .map_err(Failure::NoProgram)
}

fn enclave_beside_this_program() -> Result<Enclave, Failure> {
    let program = path_of_this_program()?;
    let folder = program.parent().unwrap_or(&program);
    Ok(Enclave::in_the_folder(folder))
}

fn settings_in(words: &[OsString]) -> Result<Settings, Failure> {
    let wishes = Wishes::in_words(words.iter().cloned())?;
    let person = Person::of_the_user_database().map_err(Failure::NoPerson)?;
    let log = wishes.folder.as_ref().map_or_else(
        || log_in(&person.home),
        |folder| folder.join(on_this_system::LOG_IN_A_FOLDER_THAT_WAS_NAMED),
    );
    let folder = wishes
        .folder
        .unwrap_or_else(|| folder_of_hanji_in(&person.home));
    Ok(Settings {
        user: User::of_this_program(),
        #[cfg(windows)]
        start_at_the_sign_in: on_this_system::start_at_the_sign_in(&folder, &person.home)?,
        folder,
        home: person.home,
        log,
        helper: path_of_this_program()?,
        environment: env::vars_os().collect(),
        #[cfg(unix)]
        caffeinate: on_this_system::CAFFEINATE.into(),
        ps: on_this_system::PS.map(Into::into),
        spoken: SPOKEN,
        limits: Limits::default(),
        clock: Instant::now,
        ends_with_its_input: wishes.ends_with_its_input,
        #[cfg(unix)]
        words: words.to_vec(),
    })
}
