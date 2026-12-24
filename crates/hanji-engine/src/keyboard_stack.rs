use crate::refusal::Refusal;
use crate::state::{PartOfTheState, StateWriter, count_of_at_most, demand};

pub const MOST_KEYBOARD_FLAGS: u8 = 31;
const MOST_ENTRIES: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct KeyboardStack {
    entries: [u8; MOST_ENTRIES],
    count: usize,
}

impl KeyboardStack {
    pub fn flags(&self) -> u8 {
        self.count
            .checked_sub(1)
            .and_then(|last| self.entries.get(last).copied())
            .unwrap_or(0)
    }

    pub fn put(&mut self, flags: u8) {
        if self.count == MOST_ENTRIES {
            self.entries.rotate_left(1);
        } else {
            self.count += 1;
        }
        self.replace(flags);
    }

    pub fn replace(&mut self, flags: u8) {
        self.count = self.count.max(1);
        if let Some(entry) = self.entries.get_mut(self.count - 1) {
            *entry = flags;
        }
    }

    pub fn take_off(&mut self, count: u16) {
        self.count = self.count.saturating_sub(usize::from(count));
    }
}

impl PartOfTheState for KeyboardStack {
    fn write_to(&self, state: &mut StateWriter) {
        state.put_a_count(self.count);
        for flags in self.entries.iter().take(self.count) {
            flags.write_to(state);
        }
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let mut stack = Self::default();
        for _ in 0..count_of_at_most(state, MOST_ENTRIES)? {
            let flags = u8::read_from(state)?;
            demand(flags <= MOST_KEYBOARD_FLAGS)?;
            stack.put(flags);
        }
        Ok(stack)
    }
}
