use std::mem;
use std::time::{Duration, Instant};

const LONGEST_WAIT: Duration = Duration::from_millis(200);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeysStruckBefore {
    StillWait,
    HaveGone,
}

#[derive(Debug, Default)]
pub struct PressesAfterTheKeysBefore {
    count: u32,
    first_came_at: Option<Instant>,
}

impl PressesAfterTheKeysBefore {
    pub fn add(&mut self, now: Instant) {
        self.count += 1;
        self.first_came_at.get_or_insert(now);
    }

    #[must_use]
    pub fn take_those_that_may_go(&mut self, keys: KeysStruckBefore, now: Instant) -> u32 {
        let has_waited_longest = self
            .first_came_at
            .is_some_and(|at| now.duration_since(at) >= LONGEST_WAIT);
        match keys {
            KeysStruckBefore::StillWait if !has_waited_longest => 0,
            KeysStruckBefore::StillWait | KeysStruckBefore::HaveGone => mem::take(self).count,
        }
    }

    #[must_use]
    pub fn is_one_waiting(&self) -> bool {
        self.count > 0
    }
}
