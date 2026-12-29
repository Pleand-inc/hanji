use std::path::Path;

const OF_ANOTHER_COMPUTER: &str = "다른 컴퓨터의 파일이라 열 수 없어요";
const GONE: &str = "파일을 찾지 못했어요. 옮겼거나 지웠는지 확인해 주세요";
const OF_ANOTHER_KIND: &str = "http, https, mailto, file 주소만 열 수 있어요";
const END_OF_A_LOCAL_NAME: &str = ".local";
const NAME_OF_EVERY_COMPUTER_FOR_ITSELF: &str = "localhost";
const DIGITS_OF_A_BYTE: usize = 2;
const SIXTEEN: u32 = 16;
#[cfg(windows)]
const START_OF_A_SHARE_OR_A_DEVICE: &str = "\\\\";

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Opening {
    InItsApp(String),
    InTheFinder(String),
    Refused(&'static str),
}

#[must_use]
pub fn name_without_local(host: &str) -> &str {
    host.strip_suffix(END_OF_A_LOCAL_NAME).unwrap_or(host)
}

fn is_this_computer(host: &str, name: &str) -> bool {
    let host = host.to_ascii_lowercase();
    let name = name.to_ascii_lowercase();
    host.is_empty()
        || host == NAME_OF_EVERY_COMPUTER_FOR_ITSELF
        || name_without_local(&host) == name_without_local(&name)
}

fn byte_written_in(digits: &[u8]) -> Option<u8> {
    let digits = str::from_utf8(digits).ok()?;
    if !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
        return None;
    }
    u8::from_str_radix(digits, SIXTEEN).ok()
}

fn path_written_in(address: &str) -> Option<String> {
    let mut bytes = Vec::new();
    let mut left = address.as_bytes();
    while let Some((first, after)) = left.split_first() {
        let written = after
            .split_at_checked(DIGITS_OF_A_BYTE)
            .filter(|_| *first == b'%')
            .and_then(|(digits, rest)| Some((byte_written_in(digits)?, rest)));
        let (byte, rest) = written.unwrap_or((*first, after));
        bytes.push(byte);
        left = rest;
    }
    String::from_utf8(bytes).ok()
}

#[cfg(windows)]
fn names_a_drive(path: &str) -> bool {
    let mut bytes = path.bytes();
    bytes
        .next()
        .is_some_and(|letter| letter.is_ascii_alphabetic())
        && bytes.next() == Some(b':')
}

fn shown_when_it_is_there(path: String) -> Opening {
    if Path::new(&path).exists() {
        Opening::InTheFinder(path)
    } else {
        Opening::Refused(GONE)
    }
}

#[cfg(windows)]
fn opening_of_the_path(written: &str) -> Opening {
    let from_the_drive = written
        .strip_prefix('/')
        .filter(|path| names_a_drive(path))
        .unwrap_or(written);
    let Ok(path) = std::path::absolute(from_the_drive) else {
        return Opening::Refused(GONE);
    };
    let path = path.to_string_lossy().into_owned();
    if path.starts_with(START_OF_A_SHARE_OR_A_DEVICE) {
        return Opening::Refused(OF_ANOTHER_COMPUTER);
    }
    shown_when_it_is_there(path)
}

#[cfg(not(windows))]
fn opening_of_the_path(written: &str) -> Opening {
    shown_when_it_is_there(written.to_owned())
}

fn opening_of_a_file(rest: &str, name_of_this_computer: &str) -> Opening {
    let (host, path) = match rest.strip_prefix("//") {
        Some(after) => after.split_at(after.find('/').unwrap_or(after.len())),
        None => ("", rest),
    };
    if !is_this_computer(host, name_of_this_computer) {
        return Opening::Refused(OF_ANOTHER_COMPUTER);
    }
    path_written_in(path).map_or(Opening::Refused(GONE), |path| opening_of_the_path(&path))
}

#[must_use]
pub fn opening_of_what_another_computer_shows(
    address: &str,
    name_of_this_computer: &str,
) -> Opening {
    let names_a_host = address
        .split_once("://")
        .and_then(|(_, rest)| rest.split('/').next())
        .is_some_and(|host| {
            !host.is_empty() && !host.eq_ignore_ascii_case(NAME_OF_EVERY_COMPUTER_FOR_ITSELF)
        });
    let is_a_file = address
        .split_once(':')
        .is_some_and(|(kind, _)| kind.eq_ignore_ascii_case("file"));
    if is_a_file && !names_a_host {
        return Opening::Refused(OF_ANOTHER_COMPUTER);
    }
    opening_of(address, name_of_this_computer)
}

#[must_use]
pub fn opening_of(address: &str, name_of_this_computer: &str) -> Opening {
    let Some((kind, rest)) = address.split_once(':') else {
        return Opening::Refused(OF_ANOTHER_KIND);
    };
    match kind.to_ascii_lowercase().as_str() {
        "http" | "https" | "mailto" => Opening::InItsApp(address.to_owned()),
        "file" => opening_of_a_file(rest, name_of_this_computer),
        _ => Opening::Refused(OF_ANOTHER_KIND),
    }
}
