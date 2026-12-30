use hanji_channel::Envelope;
use hanji_trust::{
    DeviceId, GroupId, Record, Signature, Statement, statements_in, text_of_a_challenge,
};

use super::apps::Topic;
use super::engine::Engine;
use super::holder::Holder;
use super::relaying::{Proof, Relayed};
use super::trust_in_force::Source;
use crate::carrier::{Cut, FromTheRelay, Happened, answer_to_a_challenge};

impl<E: Engine> Holder<E> {
    pub(super) fn tell_of_the_relays(&mut self) {
        self.acts.tell(Topic::RelayOfThePersonalGroup);
        self.acts.tell(Topic::RelayOfTheOrganization);
    }

    pub(super) fn take_from_a_relay(&mut self, group: GroupId, happened: Vec<Happened>) {
        for happened in happened {
            match happened {
                Happened::AttemptBegan | Happened::Said(_) => {}
                Happened::Connected => {
                    if let Some(relay) = self.channels.relays.get_mut(&group) {
                        relay.is_connected();
                    }
                }
                Happened::Came(frame) => self.hear_a_relay(group, &frame),
                Happened::Cut { why, .. } => self.a_relay_was_cut(group, &why),
            }
        }
    }

    fn a_relay_was_cut(&mut self, group: GroupId, why: &Cut) {
        if matches!(why, Cut::Replaced) {
            self.channels.relays.remove(&group);
            self.channels.replaced.insert(group);
        } else if let Some(relay) = self.channels.relays.get_mut(&group) {
            relay.is_cut(why);
        }
        self.channels_over_a_relay_are_lost(group, None);
        self.tell_of_the_relays();
    }

    pub(super) fn channels_over_a_relay_are_lost(
        &mut self,
        group: GroupId,
        of_a_device: Option<DeviceId>,
    ) {
        let lost = self
            .channels
            .open
            .iter()
            .filter(|(_, channel)| {
                channel.group() == group
                    && of_a_device.is_none_or(|device| device == channel.device())
            })
            .map(|(number, _)| *number)
            .collect::<Vec<_>>();
        for number in lost {
            self.a_channel_is_lost(number);
        }
    }

    fn hear_a_relay(&mut self, group: GroupId, frame: &[u8]) {
        let took_the_proof = self
            .channels
            .relays
            .get(&group)
            .is_some_and(Relayed::is_proven);
        if took_the_proof {
            self.hear_a_relay_that_took_the_proof(group, frame);
        } else {
            self.hear_a_relay_before_the_proof(group, frame);
        }
    }

    fn hear_a_relay_before_the_proof(&mut self, group: GroupId, frame: &[u8]) {
        let statements = self.statements_of(group);
        let Some(relay) = self.channels.relays.get_mut(&group) else {
            return;
        };
        match FromTheRelay::read(frame) {
            Ok(FromTheRelay::Challenge(challenge)) => {
                let text = text_of_a_challenge(&challenge, &relay.connection);
                let signed = self.sign_as_this_device(text);
                if let Some((relay, signed)) = self.channels.relays.get_mut(&group).zip(signed) {
                    relay.signs(signed);
                }
            }
            Ok(FromTheRelay::BringTheStatements) => relay.bring_the_record(&statements),
            Ok(FromTheRelay::Taken) => {
                relay.is_taken();
                relay.give(&statements);
                self.tell_of_the_relays();
            }
            Ok(FromTheRelay::RoomOpened(_) | FromTheRelay::NoRoomIsFree) => {}
            Err(_) => {
                if let Ok(Envelope::Statements(content)) = Envelope::read(frame) {
                    self.take_statements(statements_in(&content), Source::TheRelay);
                }
            }
        }
    }

    fn statements_of(&self, group: GroupId) -> Vec<Statement> {
        self.acts
            .trust
            .as_ref()
            .and_then(|trust| trust.record_of(group))
            .map_or_default(Record::to_give)
    }

    fn hear_a_relay_that_took_the_proof(&mut self, group: GroupId, frame: &[u8]) {
        let Some(relay) = self.channels.relays.get_mut(&group) else {
            return;
        };
        match Envelope::read(frame) {
            Ok(Envelope::Statements(content)) if content.is_empty() => {
                relay.has_given_every_statement();
            }
            Ok(Envelope::Statements(content)) => {
                self.take_statements(statements_in(&content), Source::TheRelay);
            }
            Ok(Envelope::Ping(content)) => {
                let stored = relay.has_stored(&content);
                self.the_relay_stored(&stored);
            }
            Ok(Envelope::FromAMember(device, content)) => {
                if relay.carries_channels() {
                    self.hear_a_device((group, device), &content);
                }
            }
            Ok(Envelope::NotConnected(device)) => {
                self.channels_over_a_relay_are_lost(group, Some(device));
            }
            Ok(Envelope::ToAMember(..)) | Err(_) => {}
        }
    }

    pub(super) fn hear_the_proofs_for_the_relays(&mut self) {
        let Some(own) = self.acts.own.as_ref().map(|own| own.public) else {
            return;
        };
        let mut was_not_made = false;
        for relay in self.channels.relays.values_mut() {
            match relay.proof() {
                Proof::NotAsked => {}
                Proof::Signed(bytes) => {
                    relay.answer(answer_to_a_challenge(&own, &Signature::from_bytes(bytes)));
                }
                Proof::NotMade => was_not_made = true,
            }
        }
        if was_not_made {
            self.signature_was_not_made();
        }
    }
}
