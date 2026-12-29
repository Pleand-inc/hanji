use std::io;

use hanji_protocol::numbers::RequestNumber;
use hanji_protocol::versions::Versions;
use hanji_protocol::viewer::{FromViewer, Secret, StartReport, StartResult};

use super::reporting::{messages_of, tell_over};
use crate::programs::{Outcome, Reason, Report};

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

pub fn tell_the_holder(report: &Report, spoken: Versions) -> io::Result<()> {
    let start_report = FromViewer::StartReport(StartReport {
        request: REQUEST,
        secret: Secret::new(report.secret.clone()),
        result: result_of(report.outcome),
    });
    tell_over(&report.socket, &messages_of(&start_report, spoken)?)
}
