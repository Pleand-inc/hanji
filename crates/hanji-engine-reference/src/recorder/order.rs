use std::ffi::OsString;
use std::path::PathBuf;

use hanji_engine::terminal::Size;

use super::failure::Failure;

pub const BECOME_THE_PROGRAM: &str = "--become-the-program";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Command {
    pub program: OsString,
    pub arguments: Vec<OsString>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Wanted {
    pub size: Size,
    pub output: PathBuf,
    pub command: Command,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Order {
    Record(Wanted),
    BecomeTheProgram(Command),
}

impl Order {
    pub fn in_words(mut words: impl Iterator<Item = OsString>) -> Result<Self, Failure> {
        let first = words.next();
        if first
            .as_deref()
            .is_some_and(|word| word == BECOME_THE_PROGRAM)
        {
            return command_in(words).map(Self::BecomeTheProgram);
        }
        let size = Size {
            columns: number_in(first)?,
            rows: number_in(words.next())?,
        };
        let output = words.next().ok_or(Failure::WordsNotUnderstood)?.into();
        let command = command_in(words)?;
        Ok(Self::Record(Wanted {
            size,
            output,
            command,
        }))
    }
}

fn number_in(word: Option<OsString>) -> Result<u16, Failure> {
    word.and_then(|word| word.to_str()?.parse().ok())
        .ok_or(Failure::WordsNotUnderstood)
}

fn command_in(mut words: impl Iterator<Item = OsString>) -> Result<Command, Failure> {
    Ok(Command {
        program: words.next().ok_or(Failure::WordsNotUnderstood)?,
        arguments: words.collect(),
    })
}
