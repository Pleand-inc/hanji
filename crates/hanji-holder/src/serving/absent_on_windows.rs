use std::time::{Duration, Instant};

use hanji_protocol::closing::Reason;
use hanji_system::{Interests, Ready};

use super::engine::Engine;
use super::holder::Holder;
use crate::records::{ChangeNumber, Fate};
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

    pub fn let_apps_in(&mut self, _ready: &Ready) {}

    pub fn close_the_door_for_apps(&self) {}

    #[must_use]
    pub fn wakes_for_the_door_for_apps_at(&self) -> Option<Instant> {
        None
    }

    pub fn gather_the_reach(&self, _interests: &mut Interests) {}

    #[must_use]
    pub fn wait_of_the_reach(&self) -> Option<Duration> {
        None
    }

    pub fn hear_the_acts(&mut self, _ready: &Ready) {}

    pub fn hear_the_channels(&mut self, _ready: &Ready) {}

    pub fn trust_was_settled(&mut self, _number: ChangeNumber, _fate: Fate) {}

    pub fn trust_on_disk_stands_otherwise(&mut self) {}

    pub fn another_device_may_be_attached(&mut self) {}

    pub fn what_keeps_awake_changed(&mut self) {}

    pub fn let_the_computer_sleep(&mut self) {}
}
