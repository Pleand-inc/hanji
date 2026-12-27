use std::env;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::os::unix::process::parent_id;
use std::path::PathBuf;
use std::process::{self, ExitCode, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use hanji_holder::programs::helper::{self, Step};
use hanji_holder::programs::{
    MOST_OPEN_FILES, OpenFiles, Person, Programs, Report, Room, Settings, StartRequest,
    TerminalNumber, Wanted,
};
use hanji_system::Wakes;
use rustix::process::setsid;
use rustix::termios::{OptionalActions, tcgetattr, tcgetwinsize, tcsetattr};

const PERSON: &str = "PROBE_PERSON";
const ACCEPTED: u8 = b'+';
const QUESTION_FOR_THE_CURSOR: &[u8] = b"\x1b[6n";
const LENGTH_OF_A_REPLY: usize = 6;
const LAST_KEY: u8 = 4;
const PAUSE: Duration = Duration::from_micros(200);
const LIFE_OF_A_DETACHED_PROGRAM: Duration = Duration::from_mins(1);
const MOST_DESCRIPTORS_TO_SPARE: usize = 4;

enum Failure {
    NoSuchMode,
    NoArgument,
    NotANumber(std::num::ParseIntError),
    NotStarted(helper::Failure),
    NotDone(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchMode => formatter.write_str("no such mode"),
            Self::NoArgument => formatter.write_str("an argument is missing"),
            Self::NotANumber(cause) => write!(formatter, "not a number: {cause}"),
            Self::NotStarted(cause) => write!(formatter, "not started: {cause}"),
            Self::NotDone(cause) => write!(formatter, "not done: {cause}"),
        }
    }
}

impl From<io::Error> for Failure {
    fn from(cause: io::Error) -> Self {
        Self::NotDone(cause)
    }
}

fn person_of_the_test() -> Result<Person, hanji_system::Failure> {
    let text = env::var(PERSON).map_err(io::Error::other)?;
    serde_json::from_str(&text).map_err(|cause| io::Error::from(cause).into())
}

fn tell(report: &Report) -> io::Result<()> {
    let mut stream = UnixStream::connect(&report.socket)?;
    let text = serde_json::to_string(report).map_err(io::Error::from)?;
    writeln!(stream, "{text}")?;
    let mut answer = [0];
    stream.read_exact(&mut answer)?;
    if answer == [ACCEPTED] {
        Ok(())
    } else {
        Err(io::Error::from(io::ErrorKind::PermissionDenied))
    }
}

fn argument(place: usize) -> Result<String, Failure> {
    env::args().nth(place).ok_or(Failure::NoArgument)
}

fn number(place: usize) -> Result<usize, Failure> {
    argument(place)?.parse().map_err(Failure::NotANumber)
}

fn say(line: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    writeln!(out, "{line}")?;
    out.flush()
}

fn read_without_line_editing() -> io::Result<()> {
    let mut modes = tcgetattr(io::stdin())?;
    modes.make_raw();
    tcsetattr(io::stdin(), OptionalActions::Now, &modes)?;
    say("ready")
}

fn print_what_it_is() -> Result<(), Failure> {
    say(&format!("process {} of {}", process::id(), parent_id()))?;
    for text in env::args().skip(2) {
        say(&format!("argument [{text}]"))?;
    }
    Ok(())
}

fn print_the_size() -> Result<(), Failure> {
    let size = tcgetwinsize(io::stdin()).map_err(io::Error::from)?;
    say(&format!(
        "{} columns {} rows {} by {} pixels",
        size.ws_col, size.ws_row, size.ws_xpixel, size.ws_ypixel
    ))?;
    Ok(())
}

fn read_some(most: u64) -> io::Result<Vec<u8>> {
    let mut piece = vec![0; usize::try_from(most).map_err(io::Error::other)?];
    let count = rustix::io::read(io::stdin(), &mut piece)?;
    piece.truncate(count);
    Ok(piece)
}

fn read_slowly() -> Result<(), Failure> {
    let total = number(2)?;
    let mut file = File::create(argument(3)?)?;
    read_without_line_editing()?;
    let mut seen = 0;
    while seen < total {
        let piece = read_some(100)?;
        file.write_all(&piece)?;
        seen += piece.len();
        thread::sleep(PAUSE);
    }
    Ok(())
}

fn ask_and_read() -> Result<(), Failure> {
    let questions = number(2)?;
    let total = number(3)? + questions * LENGTH_OF_A_REPLY;
    let mut file = File::create(argument(4)?)?;
    read_without_line_editing()?;
    let mut asked = 0;
    let mut seen = 0;
    while seen < total {
        if asked < questions {
            io::stdout().write_all(QUESTION_FOR_THE_CURSOR)?;
            io::stdout().flush()?;
            asked += 1;
        }
        let piece = read_some(256)?;
        file.write_all(&piece)?;
        seen += piece.len();
    }
    Ok(())
}

fn ask_and_read_slowly_until_the_last_key() -> Result<(), Failure> {
    let mut file = File::create(argument(2)?)?;
    read_without_line_editing()?;
    let mut was_told_to_end = false;
    while !was_told_to_end {
        io::stdout().write_all(QUESTION_FOR_THE_CURSOR)?;
        io::stdout().flush()?;
        let piece = read_some(100)?;
        file.write_all(&piece)?;
        was_told_to_end = piece.contains(&LAST_KEY);
        thread::sleep(PAUSE);
    }
    Ok(())
}

fn ask_after_the_first_byte() -> Result<(), Failure> {
    let mut file = File::create(argument(2)?)?;
    read_without_line_editing()?;
    let first = read_some(1)?;
    file.write_all(&first)?;
    io::stdout().write_all(QUESTION_FOR_THE_CURSOR)?;
    io::stdout().flush()?;
    let mut seen = 0;
    while seen <= LENGTH_OF_A_REPLY {
        let piece = read_some(1)?;
        file.write_all(&piece)?;
        seen += piece.len();
    }
    Ok(())
}

fn detach() -> Result<(), Failure> {
    let file = argument(2)?;
    process::Command::new(env::current_exe()?)
        .args(["detached", &file])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|child| child.id())?;
    Ok(())
}

fn live_on_detached() -> Result<(), Failure> {
    setsid().map_err(io::Error::from)?;
    fs::write(argument(2)?, process::id().to_string())?;
    thread::sleep(LIFE_OF_A_DETACHED_PROGRAM);
    Ok(())
}

fn raise_the_limit() -> Result<(), Failure> {
    let given = OpenFiles::of_this_process();
    given
        .raised_to(MOST_OPEN_FILES)
        .set()
        .map_err(io::Error::from)?;
    let present = OpenFiles::of_this_process();
    say(&format!("from {:?} to {:?}", given.soft, present.soft))?;
    Ok(())
}

fn descriptors_until_none_is_left() -> Vec<File> {
    std::iter::from_fn(|| File::open("/dev/null").ok()).collect()
}

fn drawer(terminal: u64) -> StartRequest {
    StartRequest {
        terminal: TerminalNumber(terminal),
        wanted: Wanted::DrawerShell,
        folder: "/".to_owned(),
        room: Room {
            columns: 80,
            rows: 24,
            cell_width: 8,
            cell_height: 16,
        },
    }
}

fn start_without_descriptors() -> Result<(), Failure> {
    let (_, at_the_end_of_a_program) = Wakes::pair().map_err(io::Error::from)?;
    let mut programs = Programs::new(Settings {
        helper: PathBuf::from("/usr/bin/true"),
        socket: PathBuf::from("/nowhere"),
        environment: env::vars_os().collect(),
        open_files: OpenFiles::of_this_process(),
        most_terminals: 128,
        at_the_end_of_a_program,
    });
    let mut taken = descriptors_until_none_is_left();
    let mut answers = Vec::new();
    for terminal in 0..=MOST_DESCRIPTORS_TO_SPARE {
        answers.push(
            programs
                .start(
                    drawer(u64::try_from(terminal).map_err(io::Error::other)?),
                    Instant::now(),
                )
                .map_or_else(
                    |failure| failure.reason().to_string(),
                    |_| "begun".to_owned(),
                ),
        );
        taken.pop();
    }
    drop(taken);
    say(&answers.join(" "))?;
    Ok(())
}

fn act() -> Result<(), Failure> {
    let word = argument(1)?;
    if let Some(step) = Step::named(&word) {
        return Err(Failure::NotStarted(helper::take(
            step,
            person_of_the_test,
            tell,
        )));
    }
    match word.as_str() {
        "arguments" => print_what_it_is(),
        "size" => print_the_size(),
        "slowly" => read_slowly(),
        "ask" => ask_and_read(),
        "ask-slowly" => ask_and_read_slowly_until_the_last_key(),
        "turns" => ask_after_the_first_byte(),
        "detach" => detach(),
        "detached" => live_on_detached(),
        "raise" => raise_the_limit(),
        "without-descriptors" => start_without_descriptors(),
        _ => Err(Failure::NoSuchMode),
    }
}

pub fn main() -> ExitCode {
    match act() {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            if writeln!(io::stderr(), "{failure}").is_err() {
                return ExitCode::from(2);
            }
            ExitCode::FAILURE
        }
    }
}
