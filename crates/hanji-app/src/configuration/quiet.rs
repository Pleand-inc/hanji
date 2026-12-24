use std::time::{Duration, Instant};

const QUIET_BEFORE_READING: Duration = Duration::from_millis(200);
const LONGEST_WAIT_FOR_QUIET: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Changes {
    first: Instant,
    last: Instant,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Quiet {
    changes: Option<Changes>,
}

impl Quiet {
    pub fn note_a_change(&mut self, now: Instant) {
        let first = self.changes.map_or(now, |changes| changes.first);
        self.changes = Some(Changes { first, last: now });
    }

    #[must_use]
    pub fn reads_at(&self) -> Option<Instant> {
        let Changes { first, last } = self.changes?;
        Some((last + QUIET_BEFORE_READING).min(first + LONGEST_WAIT_FOR_QUIET))
    }

    pub fn is_time_to_read(&mut self, now: Instant) -> bool {
        let is_time = self.reads_at().is_some_and(|time| time <= now);
        if is_time {
            self.changes = None;
        }
        is_time
    }
}
