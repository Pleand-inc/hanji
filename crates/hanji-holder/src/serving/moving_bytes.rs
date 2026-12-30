use hanji_channel::{
    Allowance, Carried, ChannelEvent, ChannelNumber, EndReason, Envelope, FramesOnTheWay,
};
use hanji_system::Ready;
use hanji_trust::{Answer, DeviceId, GroupId, NewerVersion, Way};

use super::apps::Topic;
use super::channels::Channels;
use super::engine::Engine;
use super::holder::Holder;
use super::open_channel::OpenChannel;
use super::telling::identity_of;
use super::trust_in_force::Source;
use crate::trusting::AccessEvent;

impl Channels {
    fn frames_on_the_way_in(&self, group: GroupId) -> FramesOnTheWay {
        let of_the_group = self
            .open
            .values()
            .filter(|channel| channel.group() == group && channel.has_something_to_send())
            .map(OpenChannel::frames_on_the_way)
            .collect::<Vec<_>>();
        FramesOnTheWay {
            of_the_channel: 0,
            of_every_channel: of_the_group.iter().sum(),
            channels: of_the_group.len(),
        }
    }

    fn allowance_of(&mut self, number: ChannelNumber, now: u64) -> Option<Allowance> {
        let channel = self
            .open
            .get(&number)
            .filter(|channel| channel.has_something_to_send())?;
        let group = channel.group();
        let frames = FramesOnTheWay {
            of_the_channel: channel.frames_on_the_way(),
            ..self.frames_on_the_way_in(group)
        };
        self.relays.get_mut(&group)?.allowance(frames, now)
    }

    fn numbers_in_their_turn(&self, group: GroupId) -> Vec<ChannelNumber> {
        let of_the_group = || {
            self.open
                .iter()
                .filter(|(_, channel)| channel.group() == group)
                .map(|(number, _)| *number)
        };
        let has_had_its_turn = |number: &ChannelNumber| Some(*number) <= self.last_that_sent;
        of_the_group()
            .filter(|number| !has_had_its_turn(number))
            .chain(of_the_group().filter(has_had_its_turn))
            .collect()
    }

    pub fn sends_next_at(&mut self, group: GroupId, now: u64) -> Option<u64> {
        let relay = self.relays.get(&group)?;
        let waits_for_the_pace = relay.sends_again_at(now);
        if waits_for_the_pace.is_some() || relay.has_unsent() {
            return waits_for_the_pace;
        }
        self.numbers_in_their_turn(group)
            .into_iter()
            .filter_map(|number| {
                let allowance = self.allowance_of(number, now)?;
                self.open.get(&number)?.acts_next_at(allowance)
            })
            .min()
            .map(|moment| moment.max(now.saturating_add(1)))
    }
}

impl<E: Engine> Holder<E> {
    pub(super) fn move_the_bytes_of_the_channels(&mut self, ready: &Ready, now: u64) {
        for channel in self.channels.open.values_mut() {
            if channel.has_output(ready) {
                channel.take_the_output();
            }
        }
        self.end_the_channels_that_the_loop_left(EndReason::WindowLeft);
        for number in self.channels.open.keys().copied().collect::<Vec<_>>() {
            let events = self
                .channels
                .open
                .get_mut(&number)
                .map_or_default(|channel| {
                    channel.pass_the_input_on((self.now, now));
                    channel.tick(now)
                });
            self.take_from_a_channel(number, events);
        }
        for group in self.channels.relays.keys().copied().collect::<Vec<_>>() {
            self.send_over_the_relay_of(group, now);
        }
    }

    #[cfg(unix)]
    pub(super) fn take_the_output_of_every_viewer(&mut self, reason_of_an_end: EndReason) {
        for channel in self.channels.open.values_mut() {
            channel.take_the_output();
        }
        self.end_the_channels_that_the_loop_left(reason_of_an_end);
    }

    fn end_the_channels_that_the_loop_left(&mut self, reason: EndReason) {
        self.end_the_channels_that(|channel| channel.was_left_by_the_loop().then_some(reason));
    }

    pub(super) fn take_a_frame(&mut self, frame: &Carried) {
        let now = self.acts.milliseconds();
        let events = self
            .channels
            .open
            .get_mut(&frame.number)
            .map_or_default(|channel| channel.receive(&frame.content, (self.now, now)));
        self.take_from_a_channel(frame.number, events);
    }

    pub(super) fn a_channel_is_lost(&mut self, number: ChannelNumber) {
        let events = self
            .channels
            .open
            .get_mut(&number)
            .map_or_default(OpenChannel::is_lost);
        self.take_from_a_channel(number, events);
    }

    fn take_from_a_channel(&mut self, number: ChannelNumber, events: Vec<ChannelEvent>) {
        if events.is_empty() {
            return;
        }
        for event in events {
            let Some(channel) = self.channels.open.get_mut(&number) else {
                return;
            };
            let device = channel.device();
            match event {
                ChannelEvent::Data(bytes) => channel.take_input(bytes),
                ChannelEvent::Statements(statements) => {
                    self.take_statements(statements, Source::AMember(device));
                }
                ChannelEvent::OpenTheNext => {}
                ChannelEvent::Ended(reason) => {
                    channel.has_ended();
                    self.log_the_end_of_a_channel(device, &reason.to_string());
                }
                ChannelEvent::Cut => {
                    channel.has_ended();
                    let (viewer, heard_last) = (channel.viewer(), channel.heard_last());
                    self.log_the_end_of_a_channel(device, "cut");
                    let reaction = self.tabs.viewer_was_cut_off(viewer, (heard_last, self.now));
                    self.react(reaction);
                }
            }
        }
        if let Some(channel) = self.channels.open.get_mut(&number) {
            channel.pass_the_input_on((self.now, self.acts.milliseconds()));
        }
    }

    fn log_the_end_of_a_channel(&mut self, device: DeviceId, reason: &str) {
        self.log_access(AccessEvent::ChannelEnded, (device, reason));
    }

    fn end_a_channel(&mut self, number: ChannelNumber, reason: EndReason) {
        let Some(channel) = self
            .channels
            .open
            .get_mut(&number)
            .filter(|channel| channel.is_open())
        else {
            return;
        };
        channel.end(reason);
        let device = channel.device();
        let viewer = channel.viewer();
        self.channels.has_to_look();
        self.log_the_end_of_a_channel(device, &reason.to_string());
        match reason {
            EndReason::TurnedOff
            | EndReason::TakenOffTheList
            | EndReason::NotAMember
            | EndReason::EndedAtTheComputer
            | EndReason::NewerVersionNeeded => self.connection_ended(viewer),
            EndReason::WindowLeft
            | EndReason::Age
            | EndReason::HandedOver
            | EndReason::FrameNotAuthentic
            | EndReason::FrameTooLarge => {}
        }
    }

    fn end_the_channels_that(&mut self, reason_of: impl Fn(&OpenChannel) -> Option<EndReason>) {
        let to_end = self
            .channels
            .open
            .iter()
            .filter_map(|(number, channel)| reason_of(channel).map(|reason| (*number, reason)))
            .collect::<Vec<_>>();
        for (number, reason) in to_end {
            self.end_a_channel(number, reason);
        }
    }

    pub(super) fn end_the_channels_of(&mut self, device: DeviceId) {
        self.end_the_channels_that(|channel| {
            (channel.device() == device).then_some(EndReason::EndedAtTheComputer)
        });
    }

    pub(super) fn leave_every_group(&mut self) {
        self.end_the_channels_that(|_| Some(EndReason::TurnedOff));
        self.channels.has_to_look();
    }

    pub(super) fn judge_the_channels(&mut self) {
        let judged = self
            .channels
            .open
            .iter()
            .filter(|(_, channel)| channel.is_open())
            .filter_map(|(number, channel)| {
                self.reason_to_end(Way {
                    group: channel.group(),
                    device: channel.device(),
                })
                .map(|reason| (*number, reason))
            })
            .collect::<Vec<_>>();
        for (number, reason) in judged {
            self.end_a_channel(number, reason);
        }
    }

    fn reason_to_end(&self, way: Way) -> Option<EndReason> {
        let needs_a_newer_version = self
            .acts
            .trust
            .as_ref()
            .and_then(|trust| trust.record_of(way.group))
            .is_some_and(|record| record.newer_version() == NewerVersion::NeededToGoOn);
        if !self.is_open_by_its_list() {
            return Some(EndReason::TurnedOff);
        }
        if needs_a_newer_version {
            return Some(EndReason::NewerVersionNeeded);
        }
        match self.answer_to_a_device(way) {
            Answer::Open => None,
            Answer::NotLetIn => Some(EndReason::TakenOffTheList),
            Answer::NotAMember | Answer::Nothing => Some(EndReason::NotAMember),
        }
    }

    pub(super) fn send_over_the_relay_of(&mut self, group: GroupId, now: u64) {
        let mut has_sent = true;
        while has_sent {
            has_sent = false;
            for number in self.channels.numbers_in_their_turn(group) {
                let Some(relay) = self.channels.relays.get_mut(&group) else {
                    return;
                };
                relay.flush(now);
                if relay.has_unsent() {
                    return;
                }
                has_sent |= self.send_a_frame_of(number, now);
            }
        }
        if let Some(relay) = self.channels.relays.get_mut(&group) {
            relay.flush(now);
        }
    }

    fn send_a_frame_of(&mut self, number: ChannelNumber, now: u64) -> bool {
        let Some(allowance) = self.channels.allowance_of(number, now) else {
            return false;
        };
        let Some(channel) = self.channels.open.get_mut(&number) else {
            return false;
        };
        let (group, device) = (channel.group(), channel.device());
        match channel.next_frame(allowance, now) {
            Ok(None) => false,
            Ok(Some(frame)) => {
                if let Some(relay) = self.channels.relays.get_mut(&group) {
                    relay.put(&Envelope::ToAMember(device, frame));
                }
                self.channels.last_that_sent = Some(number);
                true
            }
            Err(_) => {
                self.a_frame_was_not_sealed();
                self.a_channel_is_lost(number);
                false
            }
        }
    }

    pub(super) fn tell_who_is_attached(&mut self) {
        let mut attached = self
            .channels
            .open
            .values()
            .filter(|channel| channel.is_open())
            .map(|channel| identity_of(channel.device()))
            .collect::<Vec<_>>();
        attached.sort_unstable();
        attached.dedup();
        if attached != self.acts.attached {
            self.acts.attached = attached;
            self.acts.tell(Topic::Attached);
        }
    }
}
