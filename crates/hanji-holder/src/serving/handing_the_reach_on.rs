use std::mem;
use std::path::Path;
use std::time::{Duration, Instant};

use hanji_channel::EndReason;
use hanji_protocol::closing::Reason;
use hanji_trust::GroupId;
use serde::{Deserialize, Serialize};

use super::acts_on_trust::{Acts, WaitsFor};
use super::engine::Engine;
use super::holder::Holder;
use super::open_channel::OpenChannel;
use super::relaying::Relayed;
use super::waiting::Interests;

const LONGEST_FAREWELL: Duration = Duration::from_millis(500);
const BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(5);

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct WrittenReach {
    groups_whose_relay_took_another_holder: Vec<[u8; 32]>,
}

impl<E: Engine> Holder<E> {
    #[must_use]
    pub fn an_act_waits(&self) -> bool {
        let is_under_way = match &self.acts.waits {
            Some(WaitsFor::NewKeys { .. } | WaitsFor::TheDisk { .. }) => true,
            Some(WaitsFor::TheKeys(_)) | None => false,
        };
        is_under_way || self.acts.apps.values().any(|app| app.line.has_unsent())
    }

    #[must_use]
    pub fn what_the_reach_keeps(&self) -> WrittenReach {
        WrittenReach {
            groups_whose_relay_took_another_holder: self
                .channels
                .replaced
                .iter()
                .map(|group| *group.bytes())
                .collect(),
        }
    }

    pub fn takes_up_the_reach(
        &mut self,
        written: WrittenReach,
        (folder, file_of_the_log): (&Path, &Path),
    ) {
        let on_disk = self.keeping.as_an_opening().trust;
        self.acts = Acts::of_this_computer((folder, file_of_the_log), on_disk, &mut self.log);
        self.channels.replaced = written
            .groups_whose_relay_took_another_holder
            .into_iter()
            .map(GroupId::from_bytes)
            .collect();
    }

    pub fn say_farewell_to_the_other_devices(&mut self) {
        let viewers = self
            .channels
            .open
            .values()
            .map(OpenChannel::viewer)
            .collect::<Vec<_>>();
        for viewer in viewers {
            self.close(viewer, Reason::HandedOver);
        }
        let began = Instant::now();
        while began.elapsed() < LONGEST_FAREWELL && !self.has_said_farewell_to_them() {
            self.go_on_with_their_farewell();
        }
        for relay in mem::take(&mut self.channels.relays).into_values() {
            relay.end();
        }
        self.channels.open.clear();
        self.channels.has_to_look();
        if let Some(access) = &mut self.acts.access {
            access.write_what_waits();
        }
    }

    fn has_said_farewell_to_them(&self) -> bool {
        self.channels.open.is_empty()
            && self
                .channels
                .relays
                .values()
                .all(Relayed::has_sent_everything)
    }

    fn go_on_with_their_farewell(&mut self) {
        let mut interests = Interests::default();
        self.channels.gather(&mut interests);
        let ready = self
            .waiting
            .until_one_is_ready(&interests, Some(BETWEEN_TWO_LOOKS))
            .unwrap_or_default();
        self.now = (self.clock)();
        self.send_to_those_that_leave();
        self.take_the_output_of_every_viewer(EndReason::HandedOver);
        self.hear_the_channels(&ready);
    }
}
