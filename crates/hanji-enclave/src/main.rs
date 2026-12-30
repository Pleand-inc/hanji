use std::env;
use std::fmt;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use hanji_enclave::hardware;
use hanji_enclave::request::{NotUnderstood, Request};
use hanji_enclave::version::line_of_the_version;

const VERSION: &str = "--version";

enum Failure {
    UnknownArguments,
    NotRead(io::Error),
    NotUnderstood(NotUnderstood),
    OfTheHardware(hardware::Failure),
    NotWritten(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownArguments => formatter.write_str("usage: hanji-enclave [--version]"),
            Self::NotRead(cause) => write!(formatter, "the request was not read: {cause}"),
            Self::NotUnderstood(cause) => write!(formatter, "{cause}"),
            Self::OfTheHardware(cause) => write!(formatter, "{cause}"),
            Self::NotWritten(cause) => write!(formatter, "the answer was not written: {cause}"),
        }
    }
}

impl Failure {
    const fn status(&self) -> u8 {
        match self {
            Self::UnknownArguments | Self::NotRead(_) | Self::NotUnderstood(_) => 10,
            Self::OfTheHardware(
                hardware::Failure::NobodyCanBeAsked | hardware::Failure::NoTpm(_),
            ) => 11,
            Self::OfTheHardware(hardware::Failure::NotMade(_)) => 12,
            Self::OfTheHardware(hardware::Failure::NotRestored(_)) => 13,
            Self::OfTheHardware(hardware::Failure::NotConfirmed) => 14,
            Self::OfTheHardware(hardware::Failure::NotSigned(_)) => 15,
            Self::NotWritten(_) => 16,
        }
    }
}

#[cfg(windows)]
fn answer_of_this_computer(request: &Request) -> Result<Vec<u8>, hardware::Failure> {
    hanji_enclave::answering::answer(&mut hanji_enclave::windows::HardwareOfWindows, request)
}

#[cfg(not(windows))]
fn answer_of_this_computer(_: &Request) -> Result<Vec<u8>, hardware::Failure> {
    Err(hardware::Failure::NoTpm(
        "this program runs on Windows alone".to_owned(),
    ))
}

fn output() -> Result<Vec<u8>, Failure> {
    let words = env::args().skip(1).collect::<Vec<_>>();
    match words.as_slice() {
        [] => {
            let mut bytes = Vec::new();
            io::stdin()
                .read_to_end(&mut bytes)
                .map_err(Failure::NotRead)?;
            let request = Request::read(&bytes).map_err(Failure::NotUnderstood)?;
            answer_of_this_computer(&request).map_err(Failure::OfTheHardware)
        }
        [word] if word == VERSION => Ok(format!("{}\n", line_of_the_version()).into_bytes()),
        _ => Err(Failure::UnknownArguments),
    }
}

fn act() -> Result<(), Failure> {
    let mut to = io::stdout();
    to.write_all(&output()?)
        .and_then(|()| to.flush())
        .map_err(Failure::NotWritten)
}

fn main() -> ExitCode {
    match act() {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("hanji-enclave: {failure}");
            ExitCode::from(failure.status())
        }
    }
}
