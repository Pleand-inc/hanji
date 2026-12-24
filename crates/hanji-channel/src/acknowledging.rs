use std::collections::VecDeque;

const MILLISECONDS_BEFORE_AN_ACKNOWLEDGEMENT: u64 = 500;
const BYTES_THAT_ARE_ACKNOWLEDGED_AT_ONCE: usize = 65_536;
const FRAMES_THAT_ARE_ACKNOWLEDGED_AT_ONCE: u64 = 25;

#[derive(Default)]
pub struct Acknowledging {
    bytes_not_handled: VecDeque<usize>,
    handled: u64,
    told: u64,
    bytes_not_told: usize,
    not_told_since: Option<u64>,
}

impl Acknowledging {
    pub fn came(&mut self, length: usize, now: u64) {
        self.bytes_not_handled.push_back(length);
        self.count_what_is_handled(now);
    }

    pub fn handled(&mut self, bytes: usize, now: u64) {
        let mut left = bytes;
        for length in &mut self.bytes_not_handled {
            let of_this_frame = left.min(*length);
            *length -= of_this_frame;
            left -= of_this_frame;
        }
        self.bytes_not_told = self.bytes_not_told.saturating_add(bytes - left);
        self.count_what_is_handled(now);
    }

    fn count_what_is_handled(&mut self, now: u64) {
        while self.bytes_not_handled.front() == Some(&0) {
            self.bytes_not_handled.pop_front();
            self.handled += 1;
            self.not_told_since.get_or_insert(now);
        }
    }

    pub fn is_due_at(&self) -> Option<u64> {
        let since = self.not_told_since?;
        let at_once = self.bytes_not_told >= BYTES_THAT_ARE_ACKNOWLEDGED_AT_ONCE
            || self.handled - self.told >= FRAMES_THAT_ARE_ACKNOWLEDGED_AT_ONCE;
        Some(if at_once {
            since
        } else {
            since.saturating_add(MILLISECONDS_BEFORE_AN_ACKNOWLEDGEMENT)
        })
    }

    pub fn tell(&mut self) -> u64 {
        self.told = self.handled;
        self.bytes_not_told = 0;
        self.not_told_since = None;
        self.handled
    }
}
