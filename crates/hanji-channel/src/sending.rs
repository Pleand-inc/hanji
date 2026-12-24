use crate::noise::{BYTES_OF_A_TAG, MOST_BYTES_IN_A_FRAME, Side};
use crate::rules::may_send;
use std::collections::VecDeque;

pub const BYTES_BEFORE_THE_CONTENT: usize = 1;
pub const MOST_BYTES_OF_A_CONTENT: usize = MOST_BYTES_IN_A_FRAME - BYTES_BEFORE_THE_CONTENT;

const MILLISECONDS_BETWEEN_TWO_SENDINGS: u64 = 50;

struct OnTheWay {
    bytes: usize,
    sent_at: u64,
}

pub struct Sending {
    side: Side,
    written: VecDeque<u8>,
    last_data_at: Option<u64>,
    statements: VecDeque<Vec<u8>>,
    on_the_way: VecDeque<OnTheWay>,
    bytes_on_the_way: usize,
    acknowledged: u64,
}

impl Sending {
    pub const fn on(side: Side) -> Self {
        Self {
            side,
            written: VecDeque::new(),
            last_data_at: None,
            statements: VecDeque::new(),
            on_the_way: VecDeque::new(),
            bytes_on_the_way: 0,
            acknowledged: 0,
        }
    }

    pub fn write(&mut self, bytes: &[u8]) {
        self.written.extend(bytes);
    }

    pub fn give(&mut self, packs: Vec<Vec<u8>>) {
        self.statements.extend(packs);
    }

    pub fn drop_what_was_written(&mut self) {
        self.written.clear();
    }

    pub fn bytes_not_sent(&self) -> usize {
        self.written.len()
    }

    pub fn count_on_the_way(&self) -> usize {
        self.on_the_way.len()
    }

    pub fn oldest_was_sent_at(&self) -> Option<u64> {
        self.on_the_way.front().map(|frame| frame.sent_at)
    }

    pub fn has_room_for(&self, content: usize) -> bool {
        may_send(
            self.bytes_on_the_way,
            BYTES_BEFORE_THE_CONTENT + content + BYTES_OF_A_TAG,
        )
    }

    pub fn statements_may_go_at(&self) -> Option<u64> {
        self.statements
            .front()
            .filter(|pack| self.has_room_for(pack.len()))
            .map(|_| 0)
    }

    pub fn next_statements(&mut self) -> Option<Vec<u8>> {
        self.statements_may_go_at()?;
        self.statements.pop_front()
    }

    pub fn data_may_go_at(&self) -> Option<u64> {
        let length = self.length_of_the_next_data();
        if length == 0 || !self.has_room_for(length) {
            return None;
        }
        Some(match self.side {
            Side::Asking => 0,
            Side::Answering => self.last_data_at.map_or(0, |last| {
                last.saturating_add(MILLISECONDS_BETWEEN_TWO_SENDINGS)
            }),
        })
    }

    pub fn next_data(&mut self, now: u64) -> Option<Vec<u8>> {
        if self.data_may_go_at()? > now {
            return None;
        }
        self.last_data_at = Some(now);
        let length = self.length_of_the_next_data();
        Some(self.written.drain(..length).collect())
    }

    fn length_of_the_next_data(&self) -> usize {
        self.written.len().min(MOST_BYTES_OF_A_CONTENT)
    }

    pub fn went(&mut self, bytes: usize, now: u64) {
        self.bytes_on_the_way += bytes;
        self.on_the_way.push_back(OnTheWay {
            bytes,
            sent_at: now,
        });
    }

    pub fn acknowledge(&mut self, count: u64) -> bool {
        let Some(newly) = count
            .checked_sub(self.acknowledged)
            .and_then(|newly| usize::try_from(newly).ok())
            .filter(|newly| *newly <= self.on_the_way.len())
        else {
            return false;
        };
        for frame in self.on_the_way.drain(..newly) {
            self.bytes_on_the_way -= frame.bytes;
        }
        self.acknowledged = count;
        true
    }
}
