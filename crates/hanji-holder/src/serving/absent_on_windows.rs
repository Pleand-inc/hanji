use std::time::Instant;

use hanji_protocol::closing::Reason;
use hanji_system::{Interests, Ready};

use super::engine::Engine;
use super::holder::Holder;
use crate::tabs::ConnectionNumber;

impl<E: Engine> Holder<E> {
    pub(super) fn hand_over_for(&mut self, asker: ConnectionNumber) {
        self.close(asker, Reason::NewVersionMissing);
    }

    #[must_use]
    pub fn hands_over(&self) -> bool {
        false
    }

    #[must_use]
    pub fn lets_nobody_in(&self) -> bool {
        false
    }

    pub fn gather_the_handover(&self, _interests: &mut Interests) {}

    #[must_use]
    pub fn wakes_for_the_handover_at(&self) -> Option<Instant> {
        None
    }

    pub fn go_on_with_the_handover(&mut self, _ready: &Ready) {}

    pub fn break_the_handover_off(&mut self) {}
}
