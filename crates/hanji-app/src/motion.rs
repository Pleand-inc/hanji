use std::time::{Duration, Instant};

use crate::drawing::scene::Movement;

const MILLISECONDS_OF_A_STEP: u64 = 250;
const STEPS_OF_A_TURN: u64 = 8;
const STEPS_BETWEEN_TWO_BLINKS: u64 = 2;
const REST_BEFORE_THE_CURSOR_STANDS_STILL: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Step {
    pub of_the_signs: u8,
    pub is_the_cursor_drawn: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Motion {
    began: Instant,
    last_use: Instant,
}

impl Motion {
    #[must_use]
    pub fn from(now: Instant) -> Self {
        Self {
            began: now,
            last_use: now,
        }
    }

    pub fn note_a_key_or_output(&mut self, now: Instant) {
        self.last_use = now;
    }

    #[must_use]
    pub fn step(&self, now: Instant) -> Step {
        let steps = self.steps_until(now);
        let steps_since_the_last_use = steps.saturating_sub(self.steps_until(self.last_use));
        let blinks = steps_since_the_last_use / STEPS_BETWEEN_TWO_BLINKS;
        Step {
            of_the_signs: u8::try_from(steps % STEPS_OF_A_TURN).unwrap_or_default(),
            is_the_cursor_drawn: self.stands_still(now) || blinks.is_multiple_of(2),
        }
    }

    #[must_use]
    pub fn next_change(&self, movement: Movement, now: Instant) -> Option<Instant> {
        let blinks = movement.has_a_blinking_cursor && !self.stands_still(now);
        if !blinks && !movement.has_a_turning_sign {
            return None;
        }
        let next_step = (self.steps_until(now) + 1) * MILLISECONDS_OF_A_STEP;
        Some(self.began + Duration::from_millis(next_step))
    }

    fn stands_still(&self, now: Instant) -> bool {
        now.duration_since(self.last_use) >= REST_BEFORE_THE_CURSOR_STANDS_STILL
    }

    fn steps_until(&self, now: Instant) -> u64 {
        let passed = now.duration_since(self.began).as_millis();
        u64::try_from(passed).unwrap_or(u64::MAX) / MILLISECONDS_OF_A_STEP
    }
}
