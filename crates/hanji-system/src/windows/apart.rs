use std::ffi::OsStr;
use std::io::{self, ErrorKind};
use std::path::Path;

use winsafe::co::{CREATE, ERROR};
use winsafe::{CreateProcess, STARTUPINFO};

use crate::Failure;

fn text_of(word: &OsStr) -> io::Result<&str> {
    word.to_str()
        .filter(|text| !text.contains('\0'))
        .ok_or_else(|| {
            let text = "a program that is started apart takes no such word";
            io::Error::new(ErrorKind::InvalidInput, text)
        })
}

fn quoted(word: &str) -> String {
    let mut quoted = String::from('"');
    let mut backslashes = 0;
    for character in word.chars() {
        if character == '"' {
            quoted.push_str(&"\\".repeat(backslashes + 1));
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

pub fn line_of(program: &Path, words: &[&OsStr]) -> io::Result<String> {
    let mut line = vec![quoted(text_of(program.as_os_str())?)];
    for word in words {
        line.push(quoted(text_of(word)?));
    }
    Ok(line.join(" "))
}

pub fn start_apart(program: &Path, words: &[&OsStr]) -> Result<(), Failure> {
    let own = text_of(program.as_os_str())?;
    let line = line_of(program, words)?;
    let folder = program.parent().and_then(Path::to_str);
    let start = |flags| {
        let mut startup = STARTUPINFO::default();
        CreateProcess(
            Some(own),
            Some(&line),
            None,
            None,
            false,
            flags,
            &[],
            folder,
            &mut startup,
        )
        .map(drop)
    };
    start(CREATE::NO_WINDOW | CREATE::BREAKAWAY_FROM_JOB)
        .or_else(|cause| {
            if cause == ERROR::ACCESS_DENIED {
                start(CREATE::NO_WINDOW)
            } else {
                Err(cause)
            }
        })
        .map_err(|cause| io::Error::from_raw_os_error(cause.raw().cast_signed()).into())
}
