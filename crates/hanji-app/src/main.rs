#[cfg(unix)]
#[path = "main/on_unix.rs"]
mod on_this_system;
#[cfg(windows)]
#[path = "main/on_windows.rs"]
mod on_this_system;

use std::env;
use std::fmt;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use hanji_app::addresses::name_without_local;
use hanji_app::configuration::on_disk::ConfigurationOnDisk;
use hanji_app::configuration::tools::Tool;
use hanji_app::device_command::{self, Called, DEVICE};
use hanji_app::holder::installation::Installation;
use hanji_app::holder::link::Link;
use hanji_app::others::Others;
use hanji_app::others::door::place_for_commands_in;
use hanji_app::pipe::ends::{self, Ends};
use hanji_app::session::Session;
use hanji_app::update::failure::Failure as NotUpdated;
use hanji_app::update::version::Version;
use hanji_app::update::{InstalledHanji, UPDATE, Wanted};
use hanji_configuration::offers;
use hanji_configuration::output::Output;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::shipped::Shipped;
use hanji_configuration::view::View;
use hanji_holder::carrier::NetworkWatch;
use hanji_holder::enclave::Enclave;
use hanji_holder::serving::Reach;
use hanji_lisp::NotALanguage;
use hanji_system::{Waiting, name_of_this_computer, places};

const VERSION: &str = "--version";
const DEFAULT_CONFIGURATION: &str = "--default-configuration";
const QUICK_TERMINAL: &str = "--quick-terminal";
const FOLDER: &str = "--folder";
const COMMIT_OF_A_BUILD_WITHOUT_ONE: &str = "unbuilt";
const LONGEST_FAREWELL_TO_THE_HOLDER: Duration = Duration::from_millis(500);

enum Failure {
    UnknownArgument(String),
    NoFolderAfter(&'static str),
    NoFolder(io::Error),
    #[cfg(windows)]
    NoWholePath(hanji_app::holder::installation::Failure),
    #[cfg(windows)]
    NoHolder(hanji_app::holder::installation::Failure),
    NoHome,
    NoLanguage(NotALanguage),
    NoVersion,
    NoWait(hanji_system::Failure),
    NotPrinted(io::Error),
    NotCarriedOut(device_command::Failure),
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
            #[cfg(windows)]
            Self::NoWholePath(cause) | Self::NoHolder(cause) => write!(formatter, "{cause}"),
            Self::NoHome => formatter.write_str("the home folder of the user was not found"),
            Self::NoLanguage(cause) => {
                write!(
                    formatter,
                    "the language of the configuration is wrong: {cause}"
                )
            }
            Self::NoVersion => formatter.write_str("the version of this program is none"),
            Self::NoWait(cause) => write!(formatter, "the wait for the window failed: {cause}"),
            Self::NotPrinted(cause) => write!(formatter, "the output was not written: {cause}"),
            Self::NotCarriedOut(cause) => write!(formatter, "{cause}"),
            Self::Pipe(cause) => write!(formatter, "{cause}"),
        }
    }
}

#[derive(Default)]
struct Asked {
    uses_the_default: bool,
    is_the_quick_terminal: bool,
    folder: Option<PathBuf>,
}

impl Asked {
    fn of(arguments: &[String]) -> Result<Self, Failure> {
        let mut asked = Self::default();
        let mut left = arguments.iter();
        while let Some(argument) = left.next() {
            match argument.as_str() {
                DEFAULT_CONFIGURATION => asked.uses_the_default = true,
                QUICK_TERMINAL => asked.is_the_quick_terminal = true,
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
        Some((word, rest)) if word == DEVICE => ask_the_open_app(rest),
        Some((word, rest)) if word == UPDATE => update_hanji(rest),
        #[cfg(windows)]
        Some((word, _)) if word == on_this_system::START_THE_HOLDER => start_the_holder(),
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

fn update_hanji(arguments: &[String]) -> Result<ExitCode, Failure> {
    let wanted = match Wanted::with(arguments) {
        Ok(wanted) => wanted,
        Err(output) => return printed(&output),
    };
    let home = env::home_dir().ok_or(Failure::NoHome)?;
    let hanji = InstalledHanji {
        in_use: Version::of(env!("CARGO_PKG_VERSION")).ok_or(Failure::NoVersion)?,
        program: env::current_exe().map_err(Failure::NoFolder)?,
        place: places::installed_hanji_in(&home),
        folder: places::folder_of_hanji_in(&home),
        curl: places::curl_of_the_system(),
    };
    match hanji.update(&wanted, &mut io::stdout().lock()) {
        Ok(left) => {
            if let Some(place) = left {
                eprintln!("{}", NotUpdated::Stays(place));
            }
            Ok(ExitCode::SUCCESS)
        }
        Err(failure) => {
            eprintln!("{failure}");
            if let Some(cause) = failure.cause() {
                eprintln!("{cause}");
            }
            Ok(ExitCode::FAILURE)
        }
    }
}

fn folder_of_the_programs() -> Result<PathBuf, Failure> {
    let program = env::current_exe().map_err(Failure::NoFolder)?;
    Ok(program.parent().map_or_default(PathBuf::from))
}

fn installation_in(home: &Path) -> Result<Installation, Failure> {
    folder_of_the_programs().map(|programs| on_this_system::installation_in(home, programs))
}

#[cfg(windows)]
fn start_the_holder() -> Result<ExitCode, Failure> {
    let home = env::home_dir().ok_or(Failure::NoHome)?;
    installation_in(&home)?
        .start_the_holder()
        .map(|()| ExitCode::SUCCESS)
        .map_err(Failure::NoHolder)
}

fn shipped_with(installation: &Installation) -> Shipped {
    Shipped::with_the_default(on_this_system::claude_commands(installation))
}

fn run_the_tool(tool: Tool, arguments: &[String]) -> Result<ExitCode, Failure> {
    let home = env::home_dir().ok_or(Failure::NoHome)?;
    let language = offers::language().map_err(Failure::NoLanguage)?;
    let shipped = shipped_with(&installation_in(&home)?);
    let output = tool.run(
        (arguments, &mut io::stdin().lock()),
        (&home, &language, &shipped),
    );
    printed(&output)
}

fn printed(output: &Output) -> Result<ExitCode, Failure> {
    io::stdout()
        .write_all(&output.out)
        .and_then(|()| io::stderr().write_all(output.errors.as_bytes()))
        .map_err(Failure::NotPrinted)?;
    Ok(ExitCode::from(output.status))
}

fn ask_the_open_app(arguments: &[String]) -> Result<ExitCode, Failure> {
    let called = match Called::with(arguments) {
        Ok(called) => called,
        Err(output) => return printed(&output),
    };
    let folder = match called.folder {
        Some(folder) => folder,
        None => installation_in(&env::home_dir().ok_or(Failure::NoHome)?)?.folder,
    };
    let place = place_for_commands_in(&folder);
    device_command::carry_out(&called.command, &place, (io::stdout(), io::stderr()))
        .map(ExitCode::from)
        .map_err(Failure::NotCarriedOut)
}

fn session_for(asked: Asked, now: Instant) -> Result<Session, Failure> {
    let home = env::home_dir().ok_or(Failure::NoHome)?;
    let installation = match asked.folder {
        Some(folder) => Installation::in_a_folder(folder, folder_of_the_programs()?),
        None => installation_in(&home)?,
    };
    #[cfg(windows)]
    let installation = installation
        .with_the_whole_path_of_its_folder()
        .map_err(Failure::NoWholePath)?;
    let shipped = shipped_with(&installation);
    let name = name_without_local(&name_of_this_computer()).to_owned();
    let view = View {
        device: name.clone(),
        is_the_quick_terminal: asked.is_the_quick_terminal,
        ..View::default()
    };
    let places = on_this_system::places_of_the_configuration(&installation, &home);
    let configuration =
        ConfigurationOnDisk::start((shipped, view), (places, asked.uses_the_default), now)
            .map_err(Failure::NoLanguage)?;
    let mut link = Link::of(installation.clone(), env!("CARGO_PKG_VERSION"));
    link.try_to_attach(now);
    let named = (installation.folder.as_path(), name.clone());
    let mut session = Session::of((configuration, link), named, now);
    if asked.is_the_quick_terminal {
        return Ok(session.for_the_quick_terminal());
    }
    let_it_reach_others(&mut session, (&installation, name), now);
    Ok(session)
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
        tell_what_is_due(&mut ends, &mut session);
    }
    session.leave_once_it_has_sent(Instant::now() + LONGEST_FAREWELL_TO_THE_HOLDER);
    Ok(ExitCode::SUCCESS)
}

fn tell_what_is_due(ends: &mut Ends, session: &mut Session) {
    session.advance(Instant::now());
    for order in session.orders_due(Instant::now()) {
        tell(ends, session, &order);
    }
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
    let mut interests = ends.interests();
    interests.extend(session.interests());
    waiting
        .until_one_is_ready(&interests, session.longest_wait(Instant::now()))
        .map(drop)
        .map_err(Failure::NoWait)
}

fn let_it_reach_others(
    session: &mut Session,
    (installation, name): (&Installation, String),
    now: Instant,
) {
    let enclave = Enclave::in_the_folder(&installation.folder_of_the_programs);
    let network = NetworkWatch::begin()
        .inspect_err(|cause| eprintln!("hanji-app: the network is not watched: {cause}"))
        .ok();
    session.reaches_others_by(Others::of(
        (&installation.folder, name),
        (Reach::with(enclave), network),
        now,
    ));
}
