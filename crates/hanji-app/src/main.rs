use std::env;
use std::fmt;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use hanji_app::addresses::name_without_local;
use hanji_app::configuration::offers;
use hanji_app::configuration::on_disk::ConfigurationOnDisk;
use hanji_app::configuration::shipped::{ClaudeCommands, Shipped};
use hanji_app::configuration::tools::Tool;
use hanji_app::configuration::view::View;
use hanji_app::holder::installation::Installation;
use hanji_app::holder::link::Link;
use hanji_app::others::Others;
use hanji_app::others::network::NetworkWatch;
use hanji_app::pipe::ends::{self, Ends};
use hanji_app::pipe::order::Order;
use hanji_app::pipe::waiting::Waiting;
use hanji_app::session::Session;
use hanji_holder::enclave::Enclave;
use hanji_holder::serving::Reach;
use hanji_lisp::NotALanguage;
use nix::errno::Errno;
use nix::unistd::{Uid, gethostname};

const VERSION: &str = "--version";
const DEFAULT_CONFIGURATION: &str = "--default-configuration";
const FOLDER: &str = "--folder";
const PROGRAM_OF_THE_ENCLAVE: &str = "hanji-enclave";
const COMMIT_OF_A_BUILD_WITHOUT_ONE: &str = "unbuilt";

enum Failure {
    UnknownArgument(String),
    NoFolderAfter(&'static str),
    NoFolder(io::Error),
    NoHome,
    NoLanguage(NotALanguage),
    NoWait(Errno),
    NotPrinted(io::Error),
    Pipe(ends::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownArgument(argument) => write!(formatter, "{argument} is no argument"),
            Self::NoFolderAfter(argument) => write!(formatter, "{argument} needs a folder"),
            Self::NoFolder(cause) => {
                write!(formatter, "the folder of hanji-app was not found: {cause}")
            }
            Self::NoHome => formatter.write_str("the home folder of the user was not found"),
            Self::NoLanguage(cause) => {
                write!(
                    formatter,
                    "the language of the configuration is wrong: {cause}"
                )
            }
            Self::NoWait(cause) => write!(formatter, "the wait for the window failed: {cause}"),
            Self::NotPrinted(cause) => write!(formatter, "the output was not written: {cause}"),
            Self::Pipe(cause) => write!(formatter, "{cause}"),
        }
    }
}

#[derive(Default)]
struct Asked {
    uses_the_default: bool,
    folder: Option<PathBuf>,
}

impl Asked {
    fn of(arguments: &[String]) -> Result<Self, Failure> {
        let mut asked = Self::default();
        let mut left = arguments.iter();
        while let Some(argument) = left.next() {
            match argument.as_str() {
                DEFAULT_CONFIGURATION => asked.uses_the_default = true,
                FOLDER => {
                    let folder = left.next().ok_or(Failure::NoFolderAfter(FOLDER))?;
                    asked.folder = Some(folder.into());
                }
                other => return Err(Failure::UnknownArgument(other.to_owned())),
            }
        }
        Ok(asked)
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let done = match arguments.split_first() {
        Some((word, _)) if word == VERSION => {
            println!("{}", line_of_the_version());
            Ok(ExitCode::SUCCESS)
        }
        Some((word, rest)) if let Some(tool) = Tool::of(word) => run_the_tool(tool, rest),
        Some(_) | None => Asked::of(&arguments).and_then(serve_the_window),
    };
    match done {
        Ok(status) => status,
        Err(failure) => {
            eprintln!("hanji-app: {failure}");
            ExitCode::FAILURE
        }
    }
}

fn line_of_the_version() -> String {
    let version = env!("CARGO_PKG_VERSION");
    let commit = option_env!("HANJI_COMMIT").unwrap_or(COMMIT_OF_A_BUILD_WITHOUT_ONE);
    format!("hanji-app {version} {commit}")
}

fn folder_of_the_programs() -> Result<PathBuf, Failure> {
    let program = env::current_exe().map_err(Failure::NoFolder)?;
    Ok(program.parent().map_or_default(PathBuf::from))
}

fn installation_in(home: &Path) -> Result<Installation, Failure> {
    let user = Uid::current().as_raw();
    Ok(Installation::in_the_home(
        home,
        (folder_of_the_programs()?, user),
    ))
}

fn shipped_with(installation: &Installation) -> Shipped {
    let command = installation.command_that_reports_a_session();
    Shipped::with_the_default(ClaudeCommands::reporting_through(&command))
}

fn run_the_tool(tool: Tool, arguments: &[String]) -> Result<ExitCode, Failure> {
    let home = env::home_dir().ok_or(Failure::NoHome)?;
    let language = offers::language().map_err(Failure::NoLanguage)?;
    let shipped = shipped_with(&installation_in(&home)?);
    let output = tool.run(
        (arguments, &mut io::stdin().lock()),
        (&home, &language, &shipped),
    );
    io::stdout()
        .write_all(&output.out)
        .and_then(|()| io::stderr().write_all(output.errors.as_bytes()))
        .map_err(Failure::NotPrinted)?;
    Ok(ExitCode::from(output.status))
}

fn name_of_this_computer() -> String {
    let host = gethostname().unwrap_or_default();
    name_without_local(&host.to_string_lossy()).to_owned()
}

fn session_for(asked: Asked, now: Instant) -> Result<Session, Failure> {
    let home = env::home_dir().ok_or(Failure::NoHome)?;
    let installation = match asked.folder {
        Some(folder) => Installation::in_a_folder(folder, folder_of_the_programs()?),
        None => installation_in(&home)?,
    };
    let shipped = shipped_with(&installation);
    let folder = installation.folder.clone();
    let name = name_of_this_computer();
    let view = View {
        device: name.clone(),
        ..View::default()
    };
    let configuration =
        ConfigurationOnDisk::start((shipped, view), (&home, asked.uses_the_default), now)
            .map_err(Failure::NoLanguage)?;
    let others = others_beside(&installation, name.clone(), now);
    let mut link = Link::of(installation, env!("CARGO_PKG_VERSION"));
    link.try_to_attach(now);
    let mut session = Session::of((configuration, link), (&folder, name), now);
    session.reaches_others_by(others);
    Ok(session)
}

fn others_beside(installation: &Installation, name: String, now: Instant) -> Others {
    let enclave = || {
        let programs = &installation.folder_of_the_programs;
        Enclave::reached_by(programs.join(PROGRAM_OF_THE_ENCLAVE))
    };
    let reach = Reach::over(option_env!("HANJI_RELAY"), enclave())
        .inspect_err(|cause| eprintln!("hanji-app: no other computer is reached: {cause:?}"))
        .ok();
    let network = NetworkWatch::begin()
        .inspect_err(|cause| eprintln!("hanji-app: the network is not watched: {cause}"))
        .ok();
    Others::of(
        (&installation.folder, name),
        (enclave(), reach, network),
        now,
    )
}

fn serve_the_window(asked: Asked) -> Result<ExitCode, Failure> {
    let mut ends = Ends::of_this_program().map_err(Failure::Pipe)?;
    let waiting = Waiting::new().map_err(Failure::NoWait)?;
    let mut session = session_for(asked, Instant::now())?;
    while !ends.is_ended() {
        wait(&waiting, &ends, &session)?;
        ends.move_what_can_move().map_err(Failure::Pipe)?;
        while let Some(told) = ends.told().map_err(Failure::Pipe)? {
            session.take(told, Instant::now());
        }
        session.advance(Instant::now());
        for order in session.orders_due(Instant::now()) {
            tell(&mut ends, &mut session, &order);
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn tell(ends: &mut Ends, session: &mut Session, order: &Order) {
    match order.message() {
        Ok(message) => ends.tell(&message),
        Err(cause) => {
            eprintln!("hanji-app: a message was not written: {cause}");
            if let Order::Draw { number, .. } = order {
                session.app.picture_was_not_written(*number);
            }
        }
    }
}

fn wait(waiting: &Waiting, ends: &Ends, session: &Session) -> Result<(), Failure> {
    let mut interests = ends.interests().map_err(Failure::Pipe)?;
    interests.extend(session.interests().map_err(Failure::NoWait)?);
    waiting
        .until_one_is_ready(&interests, session.longest_wait(Instant::now()))
        .map_err(Failure::NoWait)
}
