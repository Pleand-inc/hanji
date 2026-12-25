use std::fmt;
use std::io::{self, ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::closing::{Closing, Reason};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::kind::FIRST_VERSION_WITH_SENT_TEXTS;
use hanji_protocol::versions::{SPOKEN, Versions};
use hanji_protocol::viewer::{FromViewer, SendText};

use super::reporting::{UNTIL_THE_NEXT_TRY, first_message_of, may_be_tried_again, message_from};
use crate::closed_ends::unless_the_other_end_has_closed;

const VERSIONS_WITH_SENT_TEXTS: Versions = Versions {
    lowest: FIRST_VERSION_WITH_SENT_TEXTS,
    ..SPOKEN
};

#[derive(Debug)]
pub enum NotTaken {
    Refused(Refusal),
    Closed(Reason),
    HolderNotReached(io::Error),
    AnswerMissing(io::Error),
}

impl fmt::Display for NotTaken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(refusal) => write!(formatter, "the holder refused the text: {refusal}"),
            Self::Closed(reason) => write!(formatter, "the holder closed the connection: {reason}"),
            Self::HolderNotReached(cause) => {
                write!(
                    formatter,
                    "no holder answered ({cause}): holder-not-reached"
                )
            }
            Self::AnswerMissing(cause) => write!(
                formatter,
                "the program may have got the text ({cause}): answer-missing"
            ),
        }
    }
}

#[derive(Debug)]
enum Stopped {
    BeforeTheTextWasTakenUp(io::Error),
    ForGood(NotTaken),
}

struct LineUntil {
    stream: UnixStream,
    last: Instant,
}

impl LineUntil {
    fn time_left(&self) -> io::Result<Duration> {
        self.last
            .checked_duration_since(Instant::now())
            .filter(|left| !left.is_zero())
            .ok_or_else(|| ErrorKind::TimedOut.into())
    }

    fn answer_to(&mut self, message: &[u8]) -> io::Result<FromHolder> {
        let written = self.write_all(message);
        match (written, message_from(self)) {
            (_, Ok(answer)) => Ok(answer),
            (Err(cause), Err(_)) | (Ok(()), Err(cause)) => Err(cause),
        }
    }
}

impl Read for LineUntil {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let left = self.time_left()?;
        unless_the_other_end_has_closed(self.stream.set_read_timeout(Some(left)))?;
        self.stream.read(buffer)
    }
}

impl Write for LineUntil {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let left = self.time_left()?;
        unless_the_other_end_has_closed(self.stream.set_write_timeout(Some(left)))?;
        self.stream.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

fn not_reached(cause: io::Error) -> Stopped {
    if may_be_tried_again(&cause) {
        Stopped::BeforeTheTextWasTakenUp(cause)
    } else {
        Stopped::ForGood(NotTaken::HolderNotReached(cause))
    }
}

fn answer_is_missing(cause: io::Error) -> Stopped {
    Stopped::ForGood(NotTaken::AnswerMissing(cause))
}

fn handed_over() -> io::Error {
    io::Error::other(Reason::HandedOver.to_string())
}

fn is_greeted_over(line: &mut LineUntil, first_message: &[u8]) -> Result<(), Stopped> {
    let said = line.answer_to(first_message).map_err(not_reached)?;
    if let FromHolder::FirstAnswer(_) = said {
        return Ok(());
    }
    let FromHolder::Closing(Closing { reason, .. }) = said else {
        return Err(not_reached(ErrorKind::InvalidData.into()));
    };
    Err(if reason == Reason::HandedOver {
        Stopped::BeforeTheTextWasTakenUp(handed_over())
    } else {
        Stopped::ForGood(NotTaken::Closed(reason))
    })
}

fn stopped_after_the_text_by(closing: Closing) -> Stopped {
    if closing.reason != Reason::HandedOver {
        Stopped::ForGood(NotTaken::Closed(closing.reason))
    } else if closing.handled_messages == 0 {
        Stopped::BeforeTheTextWasTakenUp(handed_over())
    } else {
        answer_is_missing(handed_over())
    }
}

fn is_taken_over(line: &mut LineUntil, text: &[u8]) -> Result<(), Stopped> {
    let said = line.answer_to(text).map_err(answer_is_missing)?;
    if let FromHolder::Closing(closing) = said {
        return Err(stopped_after_the_text_by(closing));
    }
    let FromHolder::Answer(answer) = said else {
        return Err(answer_is_missing(ErrorKind::InvalidData.into()));
    };
    match answer.outcome {
        Outcome::Accepted => Ok(()),
        Outcome::Refused(refusal) => Err(Stopped::ForGood(NotTaken::Refused(refusal))),
        Outcome::AcceptedWithTab(_) => Err(answer_is_missing(ErrorKind::InvalidData.into())),
    }
}

fn messages_with(text: SendText) -> io::Result<[Vec<u8>; 2]> {
    match (
        first_message_of(VERSIONS_WITH_SENT_TEXTS),
        FromViewer::SendText(text).to_bytes(),
    ) {
        (Ok(first), Ok(text)) => Ok([first, text]),
        (Err(cause), _) | (_, Err(cause)) => Err(io::Error::other(cause.to_string())),
    }
}

fn send_over_one_connection(
    socket: &Path,
    [first_message, text]: &[Vec<u8>; 2],
    last: Instant,
) -> Result<(), Stopped> {
    let stream = UnixStream::connect(socket).map_err(not_reached)?;
    let mut line = LineUntil { stream, last };
    is_greeted_over(&mut line, first_message)?;
    is_taken_over(&mut line, text)
}

pub fn send_from_outside(socket: &Path, text: SendText, last: Instant) -> Result<(), NotTaken> {
    let messages = messages_with(text).map_err(NotTaken::HolderNotReached)?;
    loop {
        match send_over_one_connection(socket, &messages, last) {
            Ok(()) => return Ok(()),
            Err(Stopped::ForGood(cause)) => return Err(cause),
            Err(Stopped::BeforeTheTextWasTakenUp(cause)) => {
                if Instant::now() + UNTIL_THE_NEXT_TRY >= last {
                    return Err(NotTaken::HolderNotReached(cause));
                }
                thread::sleep(UNTIL_THE_NEXT_TRY);
            }
        }
    }
}
