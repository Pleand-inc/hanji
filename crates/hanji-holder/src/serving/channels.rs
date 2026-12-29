use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::time::Duration;

use hanji_channel::{ChannelNumber, ChannelSecret, Openings, Strays};
use hanji_protocol::trust::StandingOfARelay;
use hanji_system::{Interests, Ready};
use hanji_trust::{GroupId, GroupKind, NewerVersion, Record, Statement, Trust, Way};

use super::engine::Engine;
use super::holder::Holder;
use super::open_channel::OpenChannel;
use super::opening::Proving;
use super::reach::Clocks;
use super::relaying::Relayed;
use super::trust_in_force::Source;
use crate::carrier::{Happened, LONGEST_TIME_BETWEEN_TWO_LOOKS, NetworkWatch, Sleeps};
use crate::trusting::{OwnKeys, removals_in};

const MILLISECONDS_BETWEEN_TWO_LOOKS_AT_THE_PLACES: u64 = 500;

#[derive(Default)]
pub struct Channels {
    pub relays: BTreeMap<GroupId, Relayed>,
    pub replaced: BTreeSet<GroupId>,
    pub open: BTreeMap<ChannelNumber, OpenChannel>,
    pub openings: Option<Openings>,
    pub proving: Vec<Proving>,
    pub strays: Strays,
    pub last_that_sent: Option<ChannelNumber>,
    pub network: Option<NetworkWatch>,
    clocks: Clocks,
    sleeps: Option<Sleeps>,
    has_to_look: bool,
    looks_at_the_places_at: u64,
    second_of_the_last_look: Option<u64>,
    wakes_at: Option<u64>,
}

impl fmt::Debug for Channels {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Channels")
            .field("relays", &self.relays)
            .field("open", &self.open)
            .field("proving", &self.proving)
            .finish_non_exhaustive()
    }
}

fn is_open_through(record: &Record, trust: &Trust) -> bool {
    trust.list().is_open_to_others()
        && record.removal_of(trust.own_identity()).is_none()
        && record.newer_version() != NewerVersion::NeededToGoOn
}

impl Channels {
    pub fn goes_by(&mut self, clocks: Clocks) {
        self.clocks = clocks;
    }

    pub fn answers_as(&mut self, own: &OwnKeys) {
        let secret = ChannelSecret::from_bytes(*own.secret.bytes());
        self.openings = Some(Openings::at(own.public.identity(), secret));
        self.proving.clear();
        self.has_to_look = true;
    }

    pub const fn has_to_look(&mut self) {
        self.has_to_look = true;
    }

    pub fn forget_who_was_replaced(&mut self) {
        self.has_to_look |= !self.replaced.is_empty();
        self.replaced.clear();
    }

    pub fn standing_of_the_relay_of(&self, group: GroupId) -> Option<StandingOfARelay> {
        if self.replaced.contains(&group) {
            return Some(StandingOfARelay::Replaced);
        }
        self.relays.get(&group).map(|relay| relay.standing.clone())
    }

    pub fn is_open_for(&self, way: Way, number: ChannelNumber) -> bool {
        self.open
            .get(&number)
            .is_some_and(|channel| channel.device() == way.device && channel.group() == way.group)
    }

    pub fn uses(&self, number: ChannelNumber) -> bool {
        self.open.contains_key(&number)
            || self
                .proving
                .iter()
                .any(|proving| proving.number() == number)
    }

    fn has_channels_of(&self, group: GroupId) -> bool {
        self.open.values().any(|channel| channel.group() == group)
    }

    pub fn give_to_the_relays(&mut self, statements: &[Statement]) {
        for (group, relay) in &mut self.relays {
            let of_the_group = statements
                .iter()
                .filter(|statement| statement.group() == *group)
                .cloned()
                .collect::<Vec<_>>();
            if relay.is_proven() && !of_the_group.is_empty() {
                relay.give(&of_the_group);
                self.has_to_look = true;
            }
        }
    }

    pub fn give_to_the_devices(
        &mut self,
        statements: &[Statement],
        (trust, source): (&Trust, Source),
    ) {
        let removals = removals_in(statements)
            .map(|(statement, _)| statement.identity())
            .collect::<BTreeSet<_>>();
        for channel in self.open.values_mut().filter(|channel| channel.is_open()) {
            let device = channel.device();
            let is_told_that_it_came = source == Source::AMember(device);
            let for_the_device = statements
                .iter()
                .filter(|statement| {
                    let is_known = trust
                        .record_of(statement.group())
                        .is_some_and(|record| record.card_of(device).is_some());
                    is_known && (!is_told_that_it_came || removals.contains(&statement.identity()))
                })
                .cloned()
                .collect::<Vec<_>>();
            if !for_the_device.is_empty() {
                channel.give(&for_the_device);
                self.has_to_look = true;
            }
        }
    }

    pub fn gather(&self, interests: &mut Interests) {
        if let Some(network) = &self.network {
            interests.wait_to_read(network);
        }
        for relay in self.relays.values() {
            relay.gather(interests);
        }
        for channel in self.open.values() {
            channel.gather(interests);
        }
        for proving in &self.proving {
            interests.wait_to_read(&proving.signed);
        }
    }

    pub fn longest_wait(&self) -> Option<Duration> {
        if self.has_to_look {
            return Some(Duration::ZERO);
        }
        let now = (self.clocks.milliseconds)();
        self.wakes_at
            .map(|moment| Duration::from_millis(moment.saturating_sub(now)))
            .into_iter()
            .chain((!self.relays.is_empty()).then_some(LONGEST_TIME_BETWEEN_TWO_LOOKS))
            .min()
    }

    fn turn(&mut self, ready: &Ready, now: u64) -> Vec<(GroupId, Vec<Happened>)> {
        let the_computer_woke = self
            .sleeps
            .get_or_insert_with(Sleeps::from_now_on)
            .the_computer_woke();
        self.relays
            .iter_mut()
            .map(|(group, relay)| {
                let happened = if the_computer_woke {
                    relay.the_computer_woke(now)
                } else {
                    relay.turn(ready, now)
                };
                (*group, happened)
            })
            .collect()
    }

    fn let_the_ended_go(&mut self, now: u64) {
        self.open.retain(|_, channel| !channel.is_done());
        let ended = self
            .relays
            .iter()
            .filter(|(group, relay)| relay.is_to_be_ended((self.has_channels_of(**group), now)))
            .map(|(group, _)| *group)
            .collect::<Vec<_>>();
        for group in ended {
            if let Some(relay) = self.relays.remove(&group) {
                relay.end();
            }
            self.open.retain(|_, channel| channel.group() != group);
            self.has_to_look = true;
        }
    }

    fn sets_its_wake(&mut self, now: u64) {
        let groups = self.relays.keys().copied().collect::<Vec<_>>();
        self.wakes_at = groups
            .into_iter()
            .filter_map(|group| self.sends_next_at(group, now))
            .min()
            .into_iter()
            .chain(self.relays.values().filter_map(Relayed::wakes_at))
            .min();
    }
}

impl<E: Engine> Holder<E> {
    pub(super) fn wait_of_the_reach(&self) -> Option<Duration> {
        if self.ends_by.is_some() {
            return None;
        }
        self.acts
            .longest_wait((self.clock)())
            .into_iter()
            .chain(self.channels.longest_wait())
            .min()
    }

    pub(super) fn hear_the_channels(&mut self, ready: &Ready) {
        let now = self.acts.milliseconds();
        let second = Some(self.acts.seconds());
        let a_place_may_have_ended = self.channels.second_of_the_last_look != second;
        if a_place_may_have_ended || now >= self.channels.looks_at_the_places_at {
            self.channels.second_of_the_last_look = second;
            self.channels.looks_at_the_places_at =
                now.saturating_add(MILLISECONDS_BETWEEN_TWO_LOOKS_AT_THE_PLACES);
            self.look_at_the_places();
        }
        if std::mem::take(&mut self.channels.has_to_look) {
            self.look_at_the_relays(now);
        }
        self.hear_the_network(ready);
        for (group, happened) in self.channels.turn(ready, now) {
            self.take_from_a_relay(group, happened);
        }
        self.hear_the_proofs_for_the_relays();
        self.hear_the_signatures();
        self.move_the_bytes_of_the_channels(ready, now);
        self.channels.let_the_ended_go(now);
        self.tell_who_is_attached();
        self.channels.sets_its_wake(now);
    }

    fn look_at_the_relays(&mut self, now: u64) {
        let (Some(trust), Some(way)) = (&self.acts.trust, &self.acts.way) else {
            return;
        };
        let own = trust.own_identity();
        let seen = (own, self.keeping.relay());
        let wanted = [GroupKind::Personal, GroupKind::Organisation]
            .into_iter()
            .filter_map(|kind| trust.record(kind))
            .filter(|record| {
                is_open_through(record, trust)
                    || self.acts.removals.hold_one_for_the_relay(record, seen)
            })
            .map(Record::group)
            .collect::<BTreeSet<_>>();
        let channels = &mut self.channels;
        channels.replaced.retain(|group| wanted.contains(group));
        for (group, relay) in &mut channels.relays {
            if wanted.contains(group) && relay.connection.device == own {
                relay.is_wanted();
            } else {
                relay.is_wanted_no_more(now);
            }
        }
        let mut began = Vec::new();
        for group in wanted {
            if !channels.relays.contains_key(&group) && !channels.replaced.contains(&group) {
                let mut relay = Relayed::for_the_group(group, (own, way));
                began.push((group, relay.connect(now)));
                channels.relays.insert(group, relay);
            }
        }
        for (group, happened) in began {
            self.take_from_a_relay(group, happened);
        }
        self.tell_of_the_relays();
    }
}
