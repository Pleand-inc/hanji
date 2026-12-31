use hanji_protocol::kind::{
    FIRST_VERSION_WITH_A_NAMED_RELAY, FIRST_VERSION_WITH_OTHER_DEVICES_ON_WINDOWS,
};
use hanji_protocol::relay::RelayHost;
use hanji_protocol::trust::FromApp;
use hanji_trust::GroupId;

use crate::others::Others;
use crate::others::adding::Adding;
use crate::others::joining::Entering;
use crate::others::news::{FromHeld, News};
use crate::others::why_not::WhyNot;

const FIRST_VERSION_THAT_REACHES_OTHERS: u16 = if cfg!(windows) {
    FIRST_VERSION_WITH_OTHER_DEVICES_ON_WINDOWS
} else {
    FIRST_VERSION_WITH_A_NAMED_RELAY
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Telling {
    NotDue,
    Due,
    Done,
}

impl Others {
    #[must_use]
    pub const fn relay(&self) -> Option<&RelayHost> {
        self.relay.as_ref()
    }

    #[must_use]
    pub fn holder_is_too_old_for_a_relay(&self) -> bool {
        self.version_of_the_holder
            .is_some_and(|version| version < FIRST_VERSION_THAT_REACHES_OTHERS)
    }

    pub(super) fn holder_is_too_old_for_keys(&self) -> bool {
        cfg!(windows) && self.holder_is_too_old_for_a_relay()
    }

    pub fn begin_with_the_relay(&mut self, relay: Option<RelayHost>) {
        self.relay = relay;
        self.look_for_the_way();
    }

    pub fn a_configuration_names(&mut self, relay: Option<RelayHost>) {
        let is_another = self.relay != relay;
        self.relay = relay;
        if is_another {
            self.leave_the_relay_before();
            self.look_for_the_way();
            self.reach_what_is_kept();
        }
        if self.relay.is_some() {
            self.group_with_an_untold_change = None;
        }
        self.telling = Telling::Due;
        self.tell_the_relay();
    }

    pub fn the_holder_speaks(&mut self, version: u16) {
        if self.version_of_the_holder != Some(version) {
            self.version_of_the_holder = Some(version);
            self.commands.are_taken();
            self.tell_the_relay();
        }
    }

    pub(super) fn the_holder_is_reached(&mut self) {
        if self.telling == Telling::Done {
            self.telling = Telling::Due;
        }
        self.tell_the_relay();
    }

    fn tell_the_relay(&mut self) {
        let is_understood =
            self.version_of_the_holder.is_some() && !self.holder_is_too_old_for_a_relay();
        if self.telling == Telling::Due
            && is_understood
            && self.line.send(&FromApp::Relay(self.relay.clone()))
        {
            self.telling = Telling::Done;
        }
    }

    pub(super) const fn why_there_is_no_way(&self) -> WhyNot {
        match self.relay {
            Some(_) => WhyNot::RelayNotReached,
            None => WhyNot::RelayNotNamed,
        }
    }

    fn look_for_the_way(&mut self) {
        self.way = self.relay.as_ref().and_then(|relay| {
            (self.way_to)(relay)
                .inspect_err(|cause| eprintln!("hanji-app: the relay is not reached: {cause:?}"))
                .ok()
        });
    }

    fn leave_the_relay_before(&mut self) {
        let now = self.milliseconds();
        for way in std::mem::take(&mut self.ways).into_values() {
            way.end(now);
        }
        self.groups_not_admitted.clear();
        self.cut_what_is_held();
        let told = self
            .adding
            .as_mut()
            .map_or_default(Adding::the_relay_is_left);
        self.take_from_adding(told);
        let told = self
            .entering
            .as_mut()
            .map_or_default(Entering::the_relay_is_left);
        self.take_from_joining(told);
    }

    fn cut_what_is_held(&mut self) {
        let why = match self.relay {
            Some(_) => WhyNot::NotConnected,
            None => WhyNot::RelayNotNamed,
        };
        let held = std::mem::take(&mut self.held).into_iter();
        for (number, mut held) in held.filter(|(_, held)| !held.is_ended()) {
            let told = if held.is_kept() {
                held.waits_for_another_relay();
                self.held.insert(number, held);
                FromHeld::IsCut(Some(why))
            } else {
                FromHeld::IsEnded(WhyNot::NotConnected)
            };
            self.news.push(News::Of(number, told));
        }
    }

    fn reach_what_is_kept(&mut self) {
        let groups: Vec<GroupId> = self.held.values().map(|held| held.called().group).collect();
        for group in groups {
            self.has_to_reach(group);
        }
    }
}
