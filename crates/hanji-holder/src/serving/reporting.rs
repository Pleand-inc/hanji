use std::io::{self, ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use hanji_protocol::answer::Outcome as OutcomeOfARequest;
use hanji_protocol::fault::NotWritten;
use hanji_protocol::first::FirstMessage;
use hanji_protocol::frame::{BYTES_OF_THE_LENGTH, length_in};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::RequestNumber;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::versions::{SPOKEN, Versions};
use hanji_protocol::viewer::{FromViewer, Secret, StartReport, StartResult};

use crate::closed_ends::unless_the_other_end_has_closed;
use crate::programs::{Outcome, Reason, Report};

const LONGEST_REPORT: Duration = Duration::from_secs(10);
pub(super) const UNTIL_THE_NEXT_TRY: Duration = Duration::from_millis(50);
const SHORTEST_WAIT: Duration = Duration::from_millis(1);
const REQUEST: RequestNumber = RequestNumber(1);

fn result_of(outcome: Outcome) -> StartResult {
    match outcome {
        Outcome::Runs => StartResult::Runs,
        Outcome::Fails(Reason::FolderMissing) => StartResult::FolderMissing,
        Outcome::Fails(Reason::CommandMissing) => StartResult::CommandMissing,
        Outcome::Fails(Reason::ShellNotStarted | Reason::StartTimedOut | Reason::NoTerminal) => {
            StartResult::ShellNotStarted
        }
    }
}

pub(super) fn first_message_of(spoken: Versions) -> Result<Vec<u8>, NotWritten> {
    let first = FirstMessage {
        versions: spoken,
        purpose: Purpose::Report,
        version_of_the_program: env!("CARGO_PKG_VERSION").to_owned(),
    };
    first.to_bytes()
}

fn messages_of(report: &FromViewer, spoken: Versions) -> io::Result<Vec<u8>> {
    match (first_message_of(spoken), report.to_bytes()) {
        (Ok(first), Ok(report)) => Ok([first, report].concat()),
        (Err(cause), _) | (_, Err(cause)) => Err(io::Error::other(cause.to_string())),
    }
}

pub(super) fn message_from(stream: &mut impl Read) -> io::Result<FromHolder> {
    let mut length = [0; BYTES_OF_THE_LENGTH];
    stream.read_exact(&mut length)?;
    let length = length_in(length).map_err(|fault| io::Error::other(fault.to_string()))?;
    let mut message = vec![0; length];
    stream.read_exact(&mut message)?;
    FromHolder::read(&message).map_err(|fault| io::Error::other(fault.to_string()))
}

fn answer_over_one_connection(
    socket: &Path,
    messages: &[u8],
    last: Instant,
) -> io::Result<OutcomeOfARequest> {
    let mut stream = UnixStream::connect(socket)?;
    let left = last
        .saturating_duration_since(Instant::now())
        .max(SHORTEST_WAIT);
    unless_the_other_end_has_closed(stream.set_read_timeout(Some(left)))?;
    unless_the_other_end_has_closed(stream.set_write_timeout(Some(left)))?;
    stream.write_all(messages)?;
    loop {
        if let FromHolder::Answer(answer) = message_from(&mut stream)? {
            return Ok(answer.outcome);
        }
    }
}

pub(super) fn may_be_tried_again(cause: &io::Error) -> bool {
    [
        ErrorKind::UnexpectedEof,
        ErrorKind::BrokenPipe,
        ErrorKind::ConnectionReset,
        ErrorKind::ConnectionRefused,
        ErrorKind::NotConnected,
    ]
    .contains(&cause.kind())
}

pub fn tell_the_holder(report: &Report, spoken: Versions) -> io::Result<()> {
    let start_report = FromViewer::StartReport(StartReport {
        request: REQUEST,
        secret: Secret::new(report.secret.clone()),
        result: result_of(report.outcome),
    });
    tell_over(&report.socket, &messages_of(&start_report, spoken)?)
}

pub fn tell_for_an_agent(socket: &Path, report: &FromViewer) -> io::Result<()> {
    tell_over(socket, &messages_of(report, SPOKEN)?)
}

fn tell_over(socket: &Path, messages: &[u8]) -> io::Result<()> {
    let last = Instant::now() + LONGEST_REPORT;
    loop {
        match answer_over_one_connection(socket, messages, last) {
            Ok(OutcomeOfARequest::Accepted) => return Ok(()),
            Ok(OutcomeOfARequest::Refused(refusal)) => {
                let refusal = refusal.to_string();
                return Err(io::Error::new(ErrorKind::PermissionDenied, refusal));
            }
            Ok(OutcomeOfARequest::AcceptedWithTab(_)) => {
                return Err(ErrorKind::InvalidData.into());
            }
            Err(cause) if may_be_tried_again(&cause) && Instant::now() < last => {
                thread::sleep(UNTIL_THE_NEXT_TRY);
            }
            Err(cause) => return Err(cause),
        }
    }
}
