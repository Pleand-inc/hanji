use hanji_channel::{EndReason, FramesOnTheWay};
use hanji_protocol::trust::{DeviceIdentity, FromApp, StatementsOfAMember};
use hanji_trust::{
    DeviceId, GroupId, GroupKind, NewerVersion, Record, Statement, bytes_of_statements,
};

use crate::others::Others;
use crate::others::call::Called;
use crate::others::held::Held;
use crate::others::news::{FromHeld, HeldNumber, News};
use crate::others::way::{Heard, Way};
use crate::others::why_not::WhyNot;

impl Others {
    fn called(&self, device: DeviceId) -> Result<Called, WhyNot> {
        let now = self.seconds();
        [GroupKind::Personal, GroupKind::Organisation]
            .into_iter()
            .filter_map(|kind| self.trust.record_with_a_place((kind, now)))
            .find(|record| record.admits(device, now))
            .map_or(Err(WhyNot::NotAMember), |record| {
                if record.newer_version() == NewerVersion::NeededToGoOn {
                    return Err(WhyNot::NewerVersionNeeded);
                }
                let card = record.card_of(device).ok_or(WhyNot::NotAMember)?;
                Ok(Called {
                    group: record.group(),
                    card: card.clone(),
                })
            })
    }

    pub fn call(&mut self, device: DeviceId) -> Result<HeldNumber, WhyNot> {
        if self.way.is_none() {
            return Err(self.why_there_is_no_way());
        }
        if self.signer.is_none() {
            return Err(WhyNot::NoOwnKeys);
        }
        let called = self.called(device)?;
        let now = self.milliseconds();
        self.last_number += 1;
        let number = HeldNumber(self.last_number);
        self.has_to_reach(called.group);
        self.held.insert(number, Held::chosen(called, now));
        Ok(number)
    }

    pub(super) fn has_to_reach(&mut self, group: GroupId) {
        let now = self.milliseconds();
        let (Some(to_the_relay), Some(signer)) = (&self.way, &self.signer) else {
            return;
        };
        let way = self
            .ways
            .entry(group)
            .or_insert_with(|| Way::to(group, (signer.device(), to_the_relay)));
        let statements = self.records.get(&group).map_or_default(Record::to_give);
        let happened = way.connect(now);
        drop(way.take(happened, (signer, &statements)));
    }

    pub fn keep(&mut self, number: HeldNumber) {
        if let Some(held) = self.held.get_mut(&number) {
            held.is_the_one_to_keep();
        }
    }

    #[must_use]
    pub fn lacks_an_acknowledgement(&self, number: HeldNumber) -> bool {
        self.held
            .get(&number)
            .is_some_and(Held::lacks_an_acknowledgement)
    }

    pub fn leave(&mut self, number: HeldNumber) {
        if let Some(held) = self.held.get_mut(&number) {
            held.end(EndReason::WindowLeft);
        }
        self.send_the_frames();
    }

    #[must_use]
    pub fn holds(&self, number: HeldNumber) -> bool {
        self.held.get(&number).is_some_and(|held| !held.is_ended())
    }

    pub fn try_at_once(&mut self) {
        self.line.send(&FromApp::ConnectAgain);
        let now = self.milliseconds();
        for held in self.held.values_mut() {
            held.try_at_once(now);
        }
        for group in self.ways.keys().copied().collect::<Vec<_>>() {
            self.has_to_reach(group);
        }
    }

    pub fn write(&mut self, number: HeldNumber, bytes: &[u8]) {
        if let Some(held) = self.held.get_mut(&number) {
            held.call.write(bytes);
        }
    }

    #[must_use]
    pub fn has_to_go_over(&self, number: HeldNumber) -> bool {
        self.held.get(&number).is_some_and(Held::has_to_go_over)
    }

    pub fn go_over(&mut self, number: HeldNumber) {
        if let Some(held) = self.held.get_mut(&number) {
            held.go_over();
        }
    }

    fn numbers_in(&self, group: GroupId) -> Vec<HeldNumber> {
        self.held
            .iter()
            .filter(|(_, held)| held.called().group == group)
            .map(|(number, _)| *number)
            .collect()
    }

    fn take_from(&mut self, number: HeldNumber, told: Vec<FromHeld>) {
        let mut told = told;
        if let Some(device) = self.held.get(&number).map(|held| held.called().device()) {
            if told.contains(&FromHeld::IsOpen) {
                self.kept_pairings.note_that_it_joined_or_left(device);
                self.give_everything(number);
            }
            for one in &told {
                if let FromHeld::Statements(statements) = one {
                    self.line
                        .send(&FromApp::StatementsOfAMember(StatementsOfAMember {
                            member: DeviceIdentity(*device.bytes()),
                            statements: bytes_of_statements(statements),
                        }));
                }
            }
        }
        told.retain(|one| !matches!(one, FromHeld::Statements(_)));
        self.news
            .extend(told.into_iter().map(|one| News::Of(number, one)));
    }

    fn give_everything(&mut self, number: HeldNumber) {
        if let Some(held) = self.held.get_mut(&number) {
            let statements = self
                .records
                .get(&held.called().group)
                .map_or_default(Record::to_give);
            held.call.give(&statements);
        }
    }

    pub(super) fn give_to_the_channels(&mut self, group: GroupId, statements: &[Statement]) {
        if statements.is_empty() {
            return;
        }
        for held in self.held.values_mut() {
            if held.called().group == group {
                held.call.give(statements);
            }
        }
    }

    pub(super) fn end_what_lost_its_place(&mut self) {
        let now = self.seconds();
        let own = self.trust.own_device();
        let reason_to_end = |record: &Record| {
            if record.newer_version() == NewerVersion::NeededToGoOn {
                return Some((EndReason::NewerVersionNeeded, WhyNot::NewerVersionNeeded));
            }
            own.filter(|own| !record.admits(*own, now))
                .map(|_| (EndReason::NotAMember, WhyNot::NotAMember))
        };
        let ended: Vec<(HeldNumber, (EndReason, WhyNot))> = self
            .held
            .iter()
            .filter(|(_, held)| !held.is_ended())
            .filter_map(|(number, held)| {
                let record = self.records.get(&held.called().group)?;
                Some((*number, reason_to_end(record)?))
            })
            .collect();
        for (number, (reason, why)) in ended {
            if let Some(held) = self.held.get_mut(&number) {
                held.end(reason);
            }
            self.news.push(News::Of(number, FromHeld::IsEnded(why)));
        }
    }

    pub(super) fn the_computer_woke(&mut self) {
        self.each_way(Way::the_computer_woke);
    }

    pub(super) fn the_network_changed(&mut self) {
        self.each_way(Way::the_network_changed);
    }

    fn each_way(&mut self, does: fn(&mut Way, u64) -> Vec<hanji_holder::carrier::Happened>) {
        let now = self.milliseconds();
        let mut heard = Vec::new();
        if let Some(signer) = &self.signer {
            for (group, way) in &mut self.ways {
                let statements = self.records.get(group).map_or_default(Record::to_give);
                let happened = does(way, now);
                heard.push((*group, way.take(happened, (signer, &statements))));
            }
        }
        for (group, heard) in heard {
            for one in heard {
                self.hear_from_a_way(group, one);
            }
        }
    }

    fn hear_from_a_way(&mut self, group: GroupId, heard: Heard) {
        let now = self.milliseconds();
        match heard {
            Heard::IsAMember => self.note_whether_the_relay_admits(group, None),
            Heard::RoomOpened(room) => self.a_room_was_opened(room),
            Heard::NoRoomIsFree => self.no_room_is_free(),
            Heard::Came(device, bytes) => {
                for number in self.numbers_in(group) {
                    let told = self
                        .held
                        .get_mut(&number)
                        .filter(|held| held.called().device() == device)
                        .map_or_default(|held| held.receive(&bytes, now));
                    self.take_from(number, told);
                }
            }
            Heard::NotConnected(device) => {
                for number in self.numbers_in(group) {
                    let told = self
                        .held
                        .get_mut(&number)
                        .filter(|held| held.called().device() == device)
                        .map_or_default(|held| held.is_not_connected(now));
                    self.take_from(number, told);
                }
            }
            Heard::Cut(cut) => {
                eprintln!("hanji-app: the connection to the relay was cut: {cut}");
                self.note_whether_the_relay_admits(group, Some(&cut));
                let why = WhyNot::of_a_cut_of_the_relay(&cut);
                for number in self.numbers_in(group) {
                    let told = self
                        .held
                        .get_mut(&number)
                        .map_or_default(|held| held.the_way_is_cut(why, now));
                    self.take_from(number, told);
                }
                self.the_way_of_a_pairing_is_cut(group);
            }
        }
    }

    pub(super) fn advance_the_connections(&mut self) {
        self.each_way(Way::turn);
        let now = self.milliseconds();
        let mut told = Vec::new();
        if let Some(signer) = &self.signer {
            for (number, held) in &mut self.held {
                let is_there = self
                    .ways
                    .get(&held.called().group)
                    .is_some_and(Way::is_a_member);
                told.push((*number, held.advance(signer, now)));
                if is_there {
                    held.the_way_is_there(signer, now);
                }
            }
        }
        for (number, told) in told {
            self.take_from(number, told);
        }
    }

    fn frames_on_the_way_in(&self, group: GroupId) -> Vec<usize> {
        self.held
            .values()
            .filter(|held| held.called().group == group)
            .flat_map(Held::calls)
            .filter_map(super::call::Call::frames_on_the_way)
            .collect()
    }

    pub fn send_the_frames(&mut self) {
        let now = self.milliseconds();
        for way in self.ways.values_mut() {
            way.flush(now);
        }
        for group in self.ways.keys().copied().collect::<Vec<_>>() {
            while self.sends_a_frame_of_each((group, now)) {}
        }
        self.held.retain(|_, held| !held.is_gone());
        let is_of_the_pairing = self.group_of_the_adding();
        let left: Vec<GroupId> = self
            .ways
            .keys()
            .copied()
            .filter(|group| Some(*group) != is_of_the_pairing && self.numbers_in(*group).is_empty())
            .collect();
        for group in left {
            if let Some(way) = self.ways.remove(&group) {
                way.end(now);
            }
        }
    }

    fn sends_a_frame_of_each(&mut self, (group, now): (GroupId, u64)) -> bool {
        let mut has_sent = false;
        for number in self.numbers_in(group) {
            let on_the_way = self.frames_on_the_way_in(group);
            let (Some(way), Some(held)) = (self.ways.get_mut(&group), self.held.get_mut(&number))
            else {
                return false;
            };
            let device = held.called().device();
            for call in held.calls_mut() {
                for frame in call.frames_for_the_way() {
                    way.put(device, frame);
                }
                way.flush(now);
                if way.has_unsent() {
                    return false;
                }
                let Some(of_the_channel) = call.frames_on_the_way() else {
                    continue;
                };
                let frames = FramesOnTheWay {
                    of_the_channel,
                    of_every_channel: on_the_way.iter().sum(),
                    channels: on_the_way.len(),
                };
                let frame = way
                    .allowance(frames, now)
                    .and_then(|allowance| call.next_frame(allowance, now));
                if let Some(frame) = frame {
                    way.put(device, frame);
                    has_sent = true;
                }
            }
            way.flush(now);
        }
        has_sent
    }

    pub(super) fn wakes_of_the_connections(&self) -> Option<u64> {
        let of_the_ways = self.ways.values().filter_map(Way::wakes_at);
        let of_the_calls = self.held.values().flat_map(|held| {
            let may_send = self
                .ways
                .get(&held.called().group)
                .is_some_and(|way| !way.has_unsent());
            let allowance = may_send.then_some(hanji_channel::Allowance::EveryFrame);
            held.calls()
                .filter_map(move |call| call.wakes_at(allowance))
                .chain(held.opens_again_at())
        });
        of_the_ways.chain(of_the_calls).min()
    }
}
