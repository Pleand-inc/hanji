use hanji_protocol::trust::{Pairing, PairingResult};
use hanji_trust::{Body, Card, DeviceId, GroupKind, Refusal, Statement, shown_name};

use super::engine::Engine;
use super::holder::Holder;
use super::trust_in_force::Source;
use crate::trusting::{AccessEvent, Change, Who};

const fn words_of(result: PairingResult) -> &'static str {
    match result {
        PairingResult::Joined => "joined",
        PairingResult::CodeDidNotMatch => "code did not match",
        PairingResult::CodeExpired => "code expired",
        PairingResult::KeysNotProven => "keys not proven",
        PairingResult::NameNotAllowed => "name not allowed",
        PairingResult::NotApproved => "not approved",
        PairingResult::RecordNotValid => "record not valid",
        PairingResult::PairingBroken => "pairing broken",
        PairingResult::OtherEndLeft => "other end left",
        PairingResult::Cancelled => "cancelled",
    }
}

fn events_of(statement: &Statement) -> Vec<(AccessEvent, DeviceId)> {
    match statement.body() {
        Body::Found(founding) => vec![(AccessEvent::GroupFounded, founding.founder.identity())],
        Body::Approve(approval) => {
            vec![(AccessEvent::DeviceApproved, approval.card.identity())]
        }
        Body::MakeAdministrator(device) => vec![(AccessEvent::AdministratorMade, *device)],
        Body::Renew(devices) => devices
            .iter()
            .map(|device| (AccessEvent::PlaceRenewed, *device))
            .collect(),
        Body::Remove(removal) => vec![(AccessEvent::DeviceRemoved, removal.device)],
        Body::Unknown(_) => vec![(AccessEvent::StatementOfAnUnknownKind, statement.signer())],
    }
}

impl<E: Engine> Holder<E> {
    pub(super) fn card_of(&self, device: DeviceId) -> Option<&Card> {
        let trust = self.acts.trust.as_ref()?;
        [GroupKind::Personal, GroupKind::Organisation]
            .into_iter()
            .filter_map(|kind| trust.record(kind))
            .find_map(|record| record.card_of(device))
    }

    pub(super) fn who_is(&self, device: DeviceId) -> Who {
        Who {
            identity: device,
            name: self.card_of(device).map(|card| shown_name(card.name())),
        }
    }

    pub(super) fn log_access(&mut self, event: AccessEvent, (device, reason): (DeviceId, &str)) {
        let who = self.who_is(device);
        if let Some(access) = &mut self.acts.access {
            access.write(event, (Some(who), reason.to_owned()));
        }
    }

    pub(super) fn log_of_this_computer(&mut self, event: AccessEvent, reason: &str) {
        let own = self.acts.own.as_ref().map(|own| own.public.identity());
        match own {
            Some(own) => self.log_access(event, (own, reason)),
            None => {
                if let Some(access) = &mut self.acts.access {
                    access.write(event, (None, reason.to_owned()));
                }
            }
        }
    }

    pub(super) fn log_the_pairing(&mut self, pairing: &Pairing) {
        match pairing {
            Pairing::Started => {
                self.log_of_this_computer(AccessEvent::PairingStarted, "a person started it");
            }
            Pairing::Ended {
                device: Some(device),
                result,
            } => {
                let device = DeviceId::from_bytes(device.0);
                self.log_access(AccessEvent::PairingEnded, (device, words_of(*result)));
            }
            Pairing::Ended {
                device: None,
                result,
            } => self.log_of_this_computer(AccessEvent::PairingEnded, words_of(*result)),
        }
    }

    pub(super) fn log_the_changes(&mut self, changes: &[Change], source: Source) {
        let reason = source.words();
        for change in changes {
            match change {
                Change::Joined { .. } => {
                    self.log_of_this_computer(AccessEvent::GroupJoined, reason);
                }
                Change::Took(statement) => {
                    for (event, device) in events_of(statement) {
                        self.log_access(event, (device, reason));
                    }
                }
                Change::LetIn(device) => self.log_access(AccessEvent::LetIn, (*device, reason)),
                Change::TakenOff(device) => {
                    self.log_access(AccessEvent::TakenOffTheList, (*device, reason));
                }
                Change::Opened => {
                    self.log_of_this_computer(AccessEvent::OpenedToOtherDevices, reason);
                }
                Change::Closed => {
                    self.log_of_this_computer(AccessEvent::ClosedToOtherDevices, reason);
                }
            }
        }
    }

    fn log_a_refusal(&mut self, event: AccessEvent, (device, reason): (DeviceId, String)) {
        let who = self.who_is(device);
        if let Some(access) = &mut self.acts.access {
            access.refused((event, who), (reason, self.now));
        }
    }

    pub(super) fn log_a_refused_channel(&mut self, device: DeviceId, reason: &str) {
        self.log_a_refusal(AccessEvent::ChannelRefused, (device, reason.to_owned()));
    }

    pub(super) fn log_a_refused_act(&mut self, refusal: Refusal) {
        if let Some(own) = self.acts.own.as_ref().map(|own| own.public.identity()) {
            self.log_a_refusal(AccessEvent::ActRefused, (own, refusal.to_string()));
        }
    }
}
