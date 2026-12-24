use std::str;

use crate::app_name::{AppName, is_a_name};
use crate::base64::{most_bytes_in, text_in};
use crate::copying::copy_of;
use crate::refusal::Refusal;
use crate::splitting::split_once;
use crate::state::{PartOfTheState, StateWriter, demand, line_of_at_most, when_it_is_there};

const MOST_BYTES_OF_A_KEY: usize = 16;
const MOST_BYTES_OF_AN_ID: usize = 128;
const MOST_PARTS_OF_AN_ID: usize = 8;
const MOST_SIGNS_OF_A_MESSAGE: usize = 2_732;
const MOST_SIGNS_OF_A_TITLE: usize = 256;
const MOST_DIGITS_OF_A_PROGRESS: usize = 3;
const WHOLE_PROGRESS: u8 = 100;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Idle,
    Working,
    Done,
    Blocked,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BlockedOn {
    Permission,
    Question,
    Auth,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Asked {
    Clear,
    Keep(Status),
}

#[derive(Debug)]
pub struct Report {
    pub id: String,
    pub status: Status,
    pub blocked_on: Option<BlockedOn>,
    pub progress: Option<u8>,
    pub app: Option<AppName>,
    pub title: Option<String>,
    pub message: Option<String>,
}

#[derive(Debug)]
pub enum Request {
    Clear(String),
    Keep(Report),
}

#[derive(Debug, Default)]
struct Pairs {
    asked: Option<Asked>,
    id: String,
    blocked_on: Option<BlockedOn>,
    progress: Option<u8>,
    app: Option<AppName>,
    title: Option<String>,
    message: Option<String>,
}

pub fn request_in(text: &[u8]) -> Result<Request, Refusal> {
    let mut pairs = Pairs::default();
    for pair in text.split(|byte| *byte == b':') {
        if let Some((key, value)) = split_once(pair, b'=') {
            pairs.take(without_spaces_around(key), without_spaces_around(value))?;
        }
    }
    match pairs.asked.ok_or(Refusal::NotTaken)? {
        Asked::Clear => Ok(Request::Clear(pairs.id)),
        Asked::Keep(status) => Ok(Request::Keep(pairs.report(status))),
    }
}

impl Status {
    fn may_have_a_kind(self) -> bool {
        match self {
            Self::Idle | Self::Working | Self::Done | Self::Error => false,
            Self::Blocked => true,
        }
    }

    fn may_have_a_progress(self) -> bool {
        match self {
            Self::Idle | Self::Done | Self::Error => false,
            Self::Working | Self::Blocked => true,
        }
    }
}

impl Pairs {
    fn take(&mut self, key: &[u8], value: &[u8]) -> Result<(), Refusal> {
        if key.len() > MOST_BYTES_OF_A_KEY {
            return Err(Refusal::NotTaken);
        }
        let has_a_sign_that_does_not_count = !value.iter().copied().all(counts_in_a_value);
        match key {
            b"id" | b"msg" | b"title" if has_a_sign_that_does_not_count => {
                return Err(Refusal::NotTaken);
            }
            _ if has_a_sign_that_does_not_count => {}
            b"id" => self.id = id_named_by(value)?,
            b"msg" => self.message = Some(line_in(value, MOST_SIGNS_OF_A_MESSAGE)?),
            b"title" => self.title = Some(line_in(value, MOST_SIGNS_OF_A_TITLE)?),
            b"state" => self.asked = asked_by(value),
            b"kind" => self.blocked_on = blocked_on(value),
            b"progress" => self.progress = progress_named_by(value),
            b"app" => self.app = AppName::named_by(value),
            _ => {}
        }
        Ok(())
    }

    fn report(self, status: Status) -> Report {
        Report {
            id: self.id,
            status,
            blocked_on: self.blocked_on.filter(|_| status.may_have_a_kind()),
            progress: self.progress.filter(|_| status.may_have_a_progress()),
            app: self.app,
            title: self.title,
            message: self.message,
        }
    }
}

fn without_spaces_around(text: &[u8]) -> &[u8] {
    let mut text = text;
    while let [b' ', rest @ ..] | [rest @ .., b' '] = text {
        text = rest;
    }
    text
}

fn counts_in_a_value(sign: u8) -> bool {
    sign.is_ascii_alphanumeric() || b"_.,+/=-".contains(&sign)
}

fn id_named_by(value: &[u8]) -> Result<String, Refusal> {
    match str::from_utf8(value) {
        Ok(id) if is_an_id(value) => Ok(copy_of(id)?),
        Ok(_) | Err(_) => Err(Refusal::NotTaken),
    }
}

fn is_an_id(value: &[u8]) -> bool {
    let mut parts = value.split(|byte| *byte == b'/');
    value.len() <= MOST_BYTES_OF_AN_ID
        && parts.clone().count() <= MOST_PARTS_OF_AN_ID
        && parts.all(is_a_name)
}

impl PartOfTheState for Report {
    fn write_to(&self, state: &mut StateWriter) {
        state.put_with_the_length(self.id.as_bytes());
        self.status.write_to(state);
        self.blocked_on.write_to(state);
        self.progress.write_to(state);
        self.app.write_to(state);
        state.put_a_text_or_none(self.title.as_deref());
        state.put_a_text_or_none(self.message.as_deref());
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let report = Self {
            id: line_of_at_most(state, MOST_BYTES_OF_AN_ID)?,
            status: Status::read_from(state)?,
            blocked_on: Option::read_from(state)?,
            progress: Option::read_from(state)?,
            app: Option::read_from(state)?,
            title: when_it_is_there(state, |state| {
                line_of_at_most(state, most_bytes_in(MOST_SIGNS_OF_A_TITLE))
            })?,
            message: when_it_is_there(state, |state| {
                line_of_at_most(state, most_bytes_in(MOST_SIGNS_OF_A_MESSAGE))
            })?,
        };
        demand(report.id.is_empty() || is_an_id(report.id.as_bytes()))?;
        demand(report.progress.is_none_or(|part| part <= WHOLE_PROGRESS))?;
        demand(report.blocked_on.is_none() || report.status.may_have_a_kind())?;
        demand(report.progress.is_none() || report.status.may_have_a_progress())?;
        Ok(report)
    }
}

fn line_in(value: &[u8], most_signs: usize) -> Result<String, Refusal> {
    if value.len() > most_signs {
        return Err(Refusal::NotTaken);
    }
    let line = text_in(value)?;
    if line.contains(char::is_control) {
        return Err(Refusal::NotTaken);
    }
    Ok(line)
}

fn asked_by(value: &[u8]) -> Option<Asked> {
    match value {
        b"clear" => Some(Asked::Clear),
        b"idle" => Some(Asked::Keep(Status::Idle)),
        b"working" => Some(Asked::Keep(Status::Working)),
        b"done" => Some(Asked::Keep(Status::Done)),
        b"blocked" => Some(Asked::Keep(Status::Blocked)),
        b"error" => Some(Asked::Keep(Status::Error)),
        _ => None,
    }
}

fn blocked_on(value: &[u8]) -> Option<BlockedOn> {
    match value {
        b"permission" => Some(BlockedOn::Permission),
        b"question" => Some(BlockedOn::Question),
        b"auth" => Some(BlockedOn::Auth),
        _ => None,
    }
}

fn progress_named_by(value: &[u8]) -> Option<u8> {
    if value.len() > MOST_DIGITS_OF_A_PROGRESS || !value.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let progress = str::from_utf8(value).ok()?.parse().ok()?;
    (progress <= WHOLE_PROGRESS).then_some(progress)
}
