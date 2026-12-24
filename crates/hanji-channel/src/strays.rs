use crate::message::{ChannelNumber, Message};
use hanji_trust::DeviceId;
use std::collections::BTreeMap;

const MILLISECONDS_BETWEEN_TWO_ANSWERS: u64 = 1_000;

#[derive(Debug, Default)]
pub struct Strays {
    answered_at: BTreeMap<DeviceId, u64>,
}

impl Strays {
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    pub fn answer_to_a_member(
        &mut self,
        member: DeviceId,
        (number, now): (ChannelNumber, u64),
    ) -> Option<Vec<u8>> {
        self.answered_at
            .retain(|_, at| now < at.saturating_add(MILLISECONDS_BETWEEN_TWO_ANSWERS));
        if self.answered_at.contains_key(&member) {
            return None;
        }
        self.answered_at.insert(member, now);
        Some(Message::NotOpen(number).to_bytes())
    }
}
