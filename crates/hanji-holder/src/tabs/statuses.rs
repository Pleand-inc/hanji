use std::collections::BTreeSet;
use std::time::Instant;

use hanji_protocol::deciding_record::main_record;
use hanji_protocol::terminal::{Status, StatusRecord};
use serde::{Deserialize, Serialize};

use super::reaction::ConnectionNumber;

pub fn is_work_that_closing_would_stop(status: Option<Status>) -> bool {
    match status {
        None | Some(Status::Working | Status::Blocked) => true,
        Some(Status::Idle | Status::Done | Status::Error) => false,
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct FinalReport {
    count: u64,
    was_seen: bool,
    #[serde(skip)]
    came_to_this_holder_at: Option<Instant>,
    #[serde(skip)]
    seen_through: BTreeSet<ConnectionNumber>,
}

impl FinalReport {
    pub const fn was_seen(&self) -> bool {
        self.was_seen
    }

    pub fn is_seen_through(&mut self, viewers: impl Iterator<Item = ConnectionNumber>) {
        self.seen_through.extend(viewers);
        self.was_seen |= !self.seen_through.is_empty();
    }

    pub fn was_not_seen_through(&mut self, viewer: ConnectionNumber, after: Instant) {
        if self
            .came_to_this_holder_at
            .is_some_and(|moment| moment > after)
            && self.seen_through.remove(&viewer)
        {
            self.was_seen = !self.seen_through.is_empty();
        }
    }
}

pub fn final_report_in(
    records: &[StatusRecord],
    before: Option<FinalReport>,
    now: Instant,
) -> Option<FinalReport> {
    let main = main_record(records)?;
    match main.status {
        Status::Done | Status::Error => Some(
            before
                .filter(|report| report.count == main.count_at_the_present_status)
                .unwrap_or_else(|| FinalReport {
                    count: main.count_at_the_present_status,
                    was_seen: false,
                    came_to_this_holder_at: Some(now),
                    seen_through: BTreeSet::new(),
                }),
        ),
        Status::Idle | Status::Working | Status::Blocked => None,
    }
}
