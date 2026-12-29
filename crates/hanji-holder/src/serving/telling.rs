use hanji_protocol::trust::{
    DeviceIdentity, GroupKind as GroupKindOfTheApp, LogOfAccess, OpenRemovals, RecordOfAGroup,
    RelayOfAGroup, StandingOfARelay, ToApp, TrustOnDisk,
};
use hanji_trust::{DeviceId, GroupKind, Record, Trust};

use super::apps::{AppNumber, Topic};
use super::engine::Engine;
use super::holder::Holder;
use crate::records::{Kept, Standing};
use crate::trusting::Access;

const fn told(kind: GroupKind) -> GroupKindOfTheApp {
    match kind {
        GroupKind::Personal => GroupKindOfTheApp::Personal,
        GroupKind::Organisation => GroupKindOfTheApp::Organisation,
    }
}

pub const fn identity_of(device: DeviceId) -> DeviceIdentity {
    DeviceIdentity(*device.bytes())
}

impl<E: Engine> Holder<E> {
    pub(super) fn answer_the_app(&mut self, to: AppNumber, message: &ToApp) {
        match message.to_bytes() {
            Ok(bytes) => {
                if let Some(app) = self.acts.apps.get_mut(&to) {
                    app.line.put(bytes);
                }
            }
            Err(cause) => self.message_was_not_written(&cause),
        }
    }

    pub(super) fn tell_the_app(&mut self, number: AppNumber) {
        while let Some(app) = self.acts.apps.get_mut(&number) {
            if !app.line.send(self.now) {
                return;
            }
            let Some(topic) = app.untold.pop_first() else {
                return;
            };
            for message in self.messages_on(topic) {
                self.answer_the_app(number, &message);
            }
        }
    }

    fn messages_on(&mut self, topic: Topic) -> Vec<ToApp> {
        match topic {
            Topic::OwnKeys => vec![ToApp::OwnKeys(self.acts.told_of_the_keys.clone())],
            Topic::PersonalRecord => self.record_in_parts(GroupKind::Personal),
            Topic::OrganisationRecord => self.record_in_parts(GroupKind::Organisation),
            Topic::LetIn => vec![ToApp::LetIn(self.devices_that_are_let_in())],
            Topic::IsOpen => vec![ToApp::IsOpenToOthers(self.is_open_by_its_list())],
            Topic::Attached => vec![ToApp::Attached(self.acts.attached.clone())],
            Topic::Removals => self.removals_in_parts(),
            Topic::TrustOnDisk => {
                vec![ToApp::TrustOnDisk(
                    match self.keeping.standing_of(Kept::Trust) {
                        Standing::Saved => TrustOnDisk::Saved,
                        Standing::NotSaved => TrustOnDisk::NotSaved,
                    },
                )]
            }
            Topic::LogOfAccess => vec![ToApp::LogOfAccess(
                self.acts
                    .access
                    .as_ref()
                    .map_or(LogOfAccess::LinesAreDropped, Access::stands),
            )],
            Topic::RelayOfThePersonalGroup => vec![self.relay_of(GroupKind::Personal)],
            Topic::RelayOfTheOrganisation => vec![self.relay_of(GroupKind::Organisation)],
        }
    }

    fn record_of(&self, kind: GroupKind) -> Option<&Record> {
        self.acts
            .trust
            .as_ref()
            .and_then(|trust| trust.record(kind))
    }

    fn record_in_parts(&self, kind: GroupKind) -> Vec<ToApp> {
        let record = self.record_of(kind).map_or_default(Record::to_bytes);
        RecordOfAGroup::in_parts(told(kind), &record)
            .into_iter()
            .map(ToApp::RecordOfAGroup)
            .collect()
    }

    fn devices_that_are_let_in(&self) -> Vec<DeviceIdentity> {
        self.acts
            .trust
            .iter()
            .flat_map(|trust| trust.list().devices())
            .map(identity_of)
            .collect()
    }

    pub(super) fn is_open_by_its_list(&self) -> bool {
        self.acts
            .trust
            .as_ref()
            .is_some_and(|trust: &Trust| trust.list().is_open_to_others())
    }

    fn removals_in_parts(&mut self) -> Vec<ToApp> {
        let seen_now = (self.keeping.relay(), self.acts.seconds());
        let open = self
            .acts
            .trust
            .as_ref()
            .map_or_default(|trust| self.acts.removals.open_ones(trust, seen_now));
        match OpenRemovals::in_parts(open) {
            Ok(parts) if parts.is_empty() => vec![ToApp::OpenRemovals(OpenRemovals {
                removals: Vec::new(),
                more_follows: false,
            })],
            Ok(parts) => parts.into_iter().map(ToApp::OpenRemovals).collect(),
            Err(cause) => {
                self.message_was_not_written(&cause);
                Vec::new()
            }
        }
    }

    fn relay_of(&self, kind: GroupKind) -> ToApp {
        let standing = self
            .record_of(kind)
            .and_then(|record| self.channels.standing_of_the_relay_of(record.group()))
            .unwrap_or(StandingOfARelay::NotWanted);
        ToApp::RelayOfAGroup(RelayOfAGroup {
            group: told(kind),
            standing,
        })
    }
}
