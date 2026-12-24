use crate::channel::Allowance;
use std::collections::VecDeque;

pub const MOST_FRAMES_A_SECOND: usize = 100;
pub const MOST_FRAMES_ON_THE_WAY: usize = 100;

const MILLISECONDS_OF_A_SECOND: u64 = 1_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FramesOnTheWay {
    pub of_the_channel: usize,
    pub of_every_channel: usize,
    pub channels: usize,
}

#[derive(Debug, Default)]
pub struct Pace {
    sent_at: VecDeque<u64>,
}

impl Pace {
    #[must_use]
    pub fn of_a_new_connection() -> Self {
        Self::default()
    }

    pub fn sent(&mut self, now: u64) {
        self.sent_at.push_back(now);
    }

    pub fn allowance(&mut self, frames: FramesOnTheWay, now: u64) -> Option<Allowance> {
        self.forget_what_is_older_than_a_second(now);
        if self.sent_at.len() >= MOST_FRAMES_A_SECOND {
            return None;
        }
        let share = (MOST_FRAMES_ON_THE_WAY / frames.channels.max(1)).max(1);
        if frames.of_every_channel < MOST_FRAMES_ON_THE_WAY && frames.of_the_channel < share {
            Some(Allowance::EveryFrame)
        } else {
            Some(Allowance::AcknowledgementsAlone)
        }
    }

    #[must_use]
    pub fn allows_the_next_at(&self) -> u64 {
        if self.sent_at.len() < MOST_FRAMES_A_SECOND {
            0
        } else {
            self.sent_at
                .front()
                .map_or(0, |first| first.saturating_add(MILLISECONDS_OF_A_SECOND))
        }
    }

    fn forget_what_is_older_than_a_second(&mut self, now: u64) {
        while self
            .sent_at
            .front()
            .is_some_and(|sent_at| now >= sent_at.saturating_add(MILLISECONDS_OF_A_SECOND))
        {
            self.sent_at.pop_front();
        }
    }
}
