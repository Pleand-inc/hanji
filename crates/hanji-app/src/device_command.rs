use std::fmt;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use hanji_configuration::output::{IT_DID_NOT_WORK, Output};
use hanji_protocol::command::{DeviceCommand, ToCommand, WayToJoin};
use hanji_protocol::fault::{Fault, NotWritten};
use hanji_system::Waiting;

use crate::holder::wire::Wire;

pub const DEVICE: &str = "device";
const FOLDER: &str = "--folder";
const STAYS_CLOSED: &str = "--closed";
const OF_AN_ORGANIZATION: &str = "--organization";
const LOSES_ITS_GROUPS: &str = "--lose-groups";
const DIGITS_OF_A_CODE: usize = 12;
const NOT_OPEN: &str = "hanji가 이 컴퓨터에서 열려 있지 않아요. hanji를 연 뒤 다시 실행해 주세요";
const ENDED_BEFORE_THE_COMMAND: &str =
    "hanji가 종료돼서 끝까지 하지 못했어요. hanji를 연 뒤 hanji device list로 확인해 주세요";
const USAGE: &str = "hanji device list
hanji device create-group
hanji device add
hanji device join [--closed] [--organization] <code of 12 digits>
hanji device access on|off
hanji device reset [--lose-groups]";

#[derive(Debug)]
pub enum Failure {
    NotWritten(NotWritten),
    NotRead(Fault),
    NoWait(hanji_system::Failure),
    NotPrinted(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotWritten(cause) => write!(formatter, "the command was not written: {cause}"),
            Self::NotRead(cause) => write!(formatter, "what hanji answered was not read: {cause}"),
            Self::NoWait(cause) => write!(formatter, "the wait for hanji failed: {cause}"),
            Self::NotPrinted(cause) => write!(formatter, "the output was not written: {cause}"),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Called {
    pub command: DeviceCommand,
    pub folder: Option<PathBuf>,
}

fn called_wrongly(what: &str) -> Output {
    Output::called_wrongly(&format!("{what}\n{USAGE}"))
}

fn is_a_code(digits: &str) -> bool {
    digits.len() == DIGITS_OF_A_CODE && digits.bytes().all(|byte| byte.is_ascii_digit())
}

fn joining_with(words: &[&str]) -> Result<DeviceCommand, Output> {
    let mut way = WayToJoin::default();
    let mut digits = String::new();
    for word in words {
        match *word {
            STAYS_CLOSED => way.stays_closed = true,
            OF_AN_ORGANIZATION => way.is_of_an_organization = true,
            typed => digits.extend(typed.split_whitespace()),
        }
    }
    if is_a_code(&digits) {
        Ok(DeviceCommand::Join(digits, way))
    } else {
        Err(called_wrongly("a code of 12 digits is needed"))
    }
}

fn command_of(words: &[&str]) -> Result<DeviceCommand, Output> {
    match words {
        ["list"] => Ok(DeviceCommand::List),
        ["create-group"] => Ok(DeviceCommand::CreateGroup),
        ["add"] => Ok(DeviceCommand::Add),
        ["join", rest @ ..] => joining_with(rest),
        ["access", "on"] => Ok(DeviceCommand::TurnOn),
        ["access", "off"] => Ok(DeviceCommand::TurnOff),
        ["reset"] => Ok(DeviceCommand::Reset {
            loses_its_groups: false,
        }),
        ["reset", LOSES_ITS_GROUPS] => Ok(DeviceCommand::Reset {
            loses_its_groups: true,
        }),
        [] => Err(called_wrongly("a word is needed after `device`")),
        other => Err(called_wrongly(&format!(
            "`device {}` is not known",
            other.join(" ")
        ))),
    }
}

impl Called {
    pub fn with(arguments: &[String]) -> Result<Self, Output> {
        let mut words: Vec<&str> = arguments.iter().map(String::as_str).collect();
        let folder = match words.iter().position(|word| *word == FOLDER) {
            Some(at) if at + 1 < words.len() => {
                let named: Vec<&str> = words.drain(at..at + 2).collect();
                named.last().map(PathBuf::from)
            }
            Some(_) => return Err(called_wrongly("a folder is needed after `--folder`")),
            None => None,
        };
        command_of(&words).map(|command| Self { command, folder })
    }
}

struct Printed<Lines, Problems> {
    lines: Lines,
    problems: Problems,
}

impl<Lines: Write, Problems: Write> Printed<Lines, Problems> {
    fn line(&mut self, text: &str) -> Result<(), Failure> {
        writeln!(self.lines, "{text}")
            .and_then(|()| self.lines.flush())
            .map_err(Failure::NotPrinted)
    }

    fn problem(&mut self, text: &str) -> Result<u8, Failure> {
        writeln!(self.problems, "{text}")
            .and_then(|()| self.problems.flush())
            .map(|()| IT_DID_NOT_WORK)
            .map_err(Failure::NotPrinted)
    }
}

pub fn carry_out(
    command: &DeviceCommand,
    place: &Path,
    (lines, problems): (impl Write, impl Write),
) -> Result<u8, Failure> {
    let mut printed = Printed { lines, problems };
    let asked = command.to_bytes().map_err(Failure::NotWritten)?;
    let waiting = Waiting::new().map_err(Failure::NoWait)?;
    let Ok(mut wire) = Wire::to_the_socket(place) else {
        return printed.problem(NOT_OPEN);
    };
    wire.put(&asked);
    loop {
        wire.move_what_can_move();
        while let Some(told) = wire
            .incoming
            .next(ToCommand::read)
            .map_err(Failure::NotRead)?
        {
            match told {
                ToCommand::Line(text) => printed.line(&text)?,
                ToCommand::Problem(text) => printed.problem(&text).map(drop)?,
                ToCommand::End(status) => return Ok(status),
            }
        }
        if wire.is_ended() {
            return printed.problem(ENDED_BEFORE_THE_COMMAND);
        }
        waiting
            .until_one_is_ready(&wire.interests(), None)
            .map_err(Failure::NoWait)?;
    }
}
