use std::mem;

use crate::typing::Held;

#[derive(Debug, Default)]
pub struct PressesAfterTheKeysBefore {
    count: u32,
    held_at_the_press: Held,
    have_the_keys_before_come: bool,
}

impl PressesAfterTheKeysBefore {
    pub fn add(&mut self, held_at_the_press: Held) {
        self.count += 1;
        self.held_at_the_press = held_at_the_press;
        self.have_the_keys_before_come = false;
    }

    #[must_use]
    pub fn come_with(&mut self, held: Held) -> bool {
        if self.count == 0 || self.have_the_keys_before_come {
            return false;
        }
        self.have_the_keys_before_come = held.holds_all_of(self.held_at_the_press);
        self.have_the_keys_before_come
    }

    #[must_use]
    pub fn take_those_that_may_go(&mut self) -> u32 {
        if self.have_the_keys_before_come {
            self.take_all()
        } else {
            0
        }
    }

    #[must_use]
    pub fn take_all(&mut self) -> u32 {
        mem::take(self).count
    }
}
