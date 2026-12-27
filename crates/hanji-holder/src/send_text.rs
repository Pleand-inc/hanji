use std::ffi::OsStr;
use std::fmt;
use std::io::{self, Read};
use std::path::Path;
use std::string::FromUtf8Error;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::thread;
use std::time::{Duration, Instant};

use hanji_protocol::answer::Refusal;
use hanji_protocol::numbers::RequestNumber;
use hanji_protocol::viewer::SendText;

use crate::serving::{NotTaken, paste_that_holds_something, send_from_outside};
use crate::tabs::is_a_session;

pub const SEND_TEXT: &str = "send-text";

const LONGEST_INPUT: Duration = Duration::from_secs(5);
const LONGEST_INPUT_AND_ANSWER: Duration = Duration::from_secs(8);
const REQUEST: RequestNumber = RequestNumber(1);

#[derive(Debug)]
pub enum Failure {
    NoThread(io::Error),
    InputNotRead(io::Error),
    InputNotInTime(RecvTimeoutError),
    InputNotUtf8(FromUtf8Error),
    NotSent(Refusal),
    NotTaken(NotTaken),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoThread(cause) => {
                write!(formatter, "no thread was begun ({cause}): text-not-read")
            }
            Self::InputNotRead(cause) => {
                write!(formatter, "the input was not read ({cause}): text-not-read")
            }
            Self::InputNotInTime(cause) => {
                write!(formatter, "the input did not end ({cause}): text-not-read")
            }
            Self::InputNotUtf8(cause) => {
                write!(formatter, "the input is no text ({cause}): text-not-read")
            }
            Self::NotSent(refusal) => write!(formatter, "the text was not sent: {refusal}"),
            Self::NotTaken(cause) => write!(formatter, "{cause}"),
        }
    }
}

fn whole_input() -> io::Result<Vec<u8>> {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;
    Ok(input)
}

fn text_in_the_input_until(last: Instant) -> Result<String, Failure> {
    let (ends, ended) = channel();
    thread::Builder::new()
        .name(SEND_TEXT.to_owned())
        .spawn(move || ends.send(whole_input()))
        .map_err(Failure::NoThread)?;
    let input = ended
        .recv_timeout(last.saturating_duration_since(Instant::now()))
        .map_err(Failure::InputNotInTime)?
        .map_err(Failure::InputNotRead)?;
    String::from_utf8(input).map_err(Failure::InputNotUtf8)
}

fn message_for(session: &OsStr, text: String) -> Result<SendText, Refusal> {
    paste_that_holds_something(&text)?;
    let session = session
        .to_str()
        .filter(|session| is_a_session(session))
        .ok_or(Refusal::SessionUnknown)?;
    Ok(SendText {
        request: REQUEST,
        session: session.to_owned(),
        text,
    })
}

pub fn send_the_input(session: &OsStr, socket: &Path, began: Instant) -> Result<(), Failure> {
    let text = text_in_the_input_until(began + LONGEST_INPUT)?;
    let message = message_for(session, text).map_err(Failure::NotSent)?;
    send_from_outside(socket, message, began + LONGEST_INPUT_AND_ANSWER).map_err(Failure::NotTaken)
}
