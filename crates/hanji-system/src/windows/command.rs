use std::collections::BTreeMap;
use std::env;
use std::ffi::{OsStr, OsString};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use conpty_oxide::blocking::Command;

use crate::{Failure, Invocation};

const FOLDERS: &str = "PATH";
const ENDINGS: &str = "PATHEXT";
const USUAL_ENDINGS: &str = ".COM;.EXE;.BAT;.CMD";
const ENDINGS_OF_THE_COMMAND_INTERPRETER: [&str; 2] = ["bat", "cmd"];
const FOLDER_OF_WINDOWS: &str = "SystemRoot";
const USUAL_FOLDER_OF_WINDOWS: &str = r"C:\Windows";
const KEEPS_A_PERCENT_SIGN: &str = "%%cd:~,";

pub fn command_interpreter() -> PathBuf {
    env::var_os(FOLDER_OF_WINDOWS)
        .map_or_else(|| PathBuf::from(USUAL_FOLDER_OF_WINDOWS), PathBuf::from)
        .join(r"System32\cmd.exe")
}

fn value_of(name: &str, environment: &BTreeMap<OsString, OsString>) -> Option<OsString> {
    environment
        .iter()
        .find(|(other, _)| other.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.clone())
}

fn endings_in(list: &str) -> Vec<String> {
    list.split(';')
        .map(str::trim)
        .filter(|ending| ending.len() > 1 && ending.starts_with('.'))
        .map(str::to_owned)
        .collect()
}

pub fn endings_of_programs(given: Option<OsString>) -> Vec<String> {
    given
        .and_then(|list| list.into_string().ok())
        .map(|list| endings_in(&list))
        .filter(|endings| !endings.is_empty())
        .unwrap_or_else(|| endings_in(USUAL_ENDINGS))
}

pub fn ends_with_one_of(endings: &[String], path: &Path) -> bool {
    path.extension().is_some_and(|own| {
        endings
            .iter()
            .filter_map(|ending| ending.strip_prefix('.'))
            .any(|ending| own.eq_ignore_ascii_case(ending))
    })
}

fn with_an_ending(path: &Path, endings: &[String]) -> Option<PathBuf> {
    let as_it_is = Some(path.to_owned()).filter(|path| ends_with_one_of(endings, path));
    let with_each = endings.iter().map(|ending| {
        let mut name = path.as_os_str().to_owned();
        name.push(ending);
        PathBuf::from(name)
    });
    as_it_is
        .into_iter()
        .chain(with_each)
        .find(|path| path.is_file())
}

fn folders_that_may_hold(start: &Invocation) -> Vec<PathBuf> {
    if start.program.components().count() > 1 || start.program.is_absolute() {
        return vec![start.folder.clone().unwrap_or_default()];
    }
    value_of(FOLDERS, &start.environment).map_or_default(|folders| {
        env::split_paths(&folders)
            .filter(|folder| folder.is_absolute())
            .collect()
    })
}

fn program_of(start: &Invocation) -> io::Result<PathBuf> {
    let endings = endings_of_programs(value_of(ENDINGS, &start.environment));
    folders_that_may_hold(start)
        .iter()
        .find_map(|folder| with_an_ending(&folder.join(&start.program), &endings))
        .ok_or_else(|| {
            let text = format!("no program {} was found", start.program.display());
            io::Error::new(ErrorKind::NotFound, text)
        })
}

fn text_of(argument: &OsStr) -> io::Result<&str> {
    argument
        .to_str()
        .filter(|text| !text.contains(['\0', '\r', '\n']))
        .ok_or_else(|| {
            let text = "a file of the command interpreter takes no such argument";
            io::Error::new(ErrorKind::InvalidInput, text)
        })
}

fn quoted(argument: &str) -> String {
    let mut quoted = String::from('"');
    let mut backslashes = 0;
    for character in argument.chars() {
        match character {
            '"' => {
                quoted.push_str(&"\\".repeat(backslashes));
                quoted.push('"');
            }
            '%' => quoted.push_str(KEEPS_A_PERCENT_SIGN),
            _ => {}
        }
        backslashes = if character == '\\' {
            backslashes + 1
        } else {
            0
        };
        quoted.push(character);
    }
    quoted.push_str(&"\\".repeat(backslashes));
    quoted.push('"');
    quoted
}

fn line_for_the_command_interpreter(file: &Path, start: &Invocation) -> io::Result<String> {
    let mut words = vec![format!("\"{}\"", text_of(file.as_os_str())?)];
    for argument in &start.arguments {
        words.push(quoted(text_of(argument)?));
    }
    Ok(format!("/e:ON /v:OFF /d /s /c \"{}\"", words.join(" ")))
}

fn runs_in_the_command_interpreter(program: &Path) -> bool {
    program.extension().is_some_and(|ending| {
        ENDINGS_OF_THE_COMMAND_INTERPRETER
            .iter()
            .any(|other| ending.eq_ignore_ascii_case(other))
    })
}

fn is_a_name(name: &OsStr) -> bool {
    !name.is_empty() && !name.as_encoded_bytes().contains(&b'=')
}

pub fn command_of(start: &Invocation) -> Result<Command, Failure> {
    let program = program_of(start)?;
    let mut command = if runs_in_the_command_interpreter(&program) {
        let mut command = Command::new(command_interpreter());
        command.raw_arg(line_for_the_command_interpreter(&program, start)?);
        command
    } else {
        let mut command = Command::new(program);
        command.args(&start.arguments);
        command
    };
    command
        .env_clear()
        .envs(start.environment.iter().filter(|(name, _)| is_a_name(name)));
    if let Some(folder) = &start.folder {
        command.current_dir(folder);
    }
    Ok(command)
}
