use hanji_protocol::trust::{
    DeviceIdentity, GroupKind as ToldKind, LogOfAccess, OpenRemoval, OwnKeys, RecordOfAGroup,
    StandingOfARelay, ToApp, TrustOnDisk,
};
use hanji_trust::{DeviceId, GroupKind, Keys, Record};

#[must_use]
pub fn device_of(identity: DeviceIdentity) -> DeviceId {
    DeviceId::from_bytes(identity.0)
}

#[must_use]
pub const fn kind_of(told: ToldKind) -> GroupKind {
    match told {
        ToldKind::Personal => GroupKind::Personal,
        ToldKind::Organisation => GroupKind::Organisation,
    }
}

#[derive(Debug, Default)]
struct KnownRecord {
    parts: Vec<u8>,
    record: Option<Record>,
    is_told: bool,
    relay: Option<StandingOfARelay>,
}

impl KnownRecord {
    fn take(&mut self, told: RecordOfAGroup) {
        self.parts.extend(told.part);
        if told.more_follows {
            return;
        }
        let bytes = std::mem::take(&mut self.parts);
        self.is_told = true;
        self.record = if bytes.is_empty() {
            None
        } else {
            Record::read(&bytes)
                .inspect_err(|cause| eprintln!("hanji-app: a record was not read: {cause}"))
                .ok()
        };
    }
}

#[derive(Debug, Default)]
pub struct KnownTrust {
    personal: KnownRecord,
    organisation: KnownRecord,
    parts_of_the_removals: Vec<OpenRemoval>,
    pub own_keys: Option<OwnKeys>,
    pub let_in: Option<Vec<DeviceId>>,
    pub is_open: Option<bool>,
    pub attached: Option<Vec<DeviceId>>,
    pub removals: Option<Vec<OpenRemoval>>,
    pub on_disk: Option<TrustOnDisk>,
    pub log_of_access: Option<LogOfAccess>,
}

impl KnownTrust {
    fn of(&self, kind: GroupKind) -> &KnownRecord {
        match kind {
            GroupKind::Personal => &self.personal,
            GroupKind::Organisation => &self.organisation,
        }
    }

    fn of_mut(&mut self, kind: GroupKind) -> &mut KnownRecord {
        match kind {
            GroupKind::Personal => &mut self.personal,
            GroupKind::Organisation => &mut self.organisation,
        }
    }

    #[must_use]
    pub fn record(&self, kind: GroupKind) -> Option<&Record> {
        self.of(kind).record.as_ref()
    }

    #[must_use]
    pub fn relay(&self, kind: GroupKind) -> Option<&StandingOfARelay> {
        self.of(kind).relay.as_ref()
    }

    #[must_use]
    pub fn is_told(&self) -> bool {
        self.personal.is_told && self.organisation.is_told && self.own_keys.is_some()
    }

    #[must_use]
    pub fn own(&self) -> Option<Keys> {
        match self.own_keys.as_ref()? {
            OwnKeys::Made(bytes) => Keys::at_the_start(bytes)
                .inspect_err(|cause| eprintln!("hanji-app: the own keys were not read: {cause}"))
                .ok()
                .map(|(keys, _)| keys),
            OwnKeys::NotMade | OwnKeys::OfAnotherComputer => None,
        }
    }

    #[must_use]
    pub fn own_device(&self) -> Option<DeviceId> {
        self.own().map(|keys| keys.identity())
    }

    #[must_use]
    pub fn was_removed_from(&self, kind: GroupKind) -> bool {
        self.record(kind)
            .zip(self.own_device())
            .is_some_and(|(record, own)| record.removal_of(own).is_some())
    }

    #[must_use]
    pub fn record_with_a_place(&self, (kind, now): (GroupKind, u64)) -> Option<&Record> {
        let own = self.own_device()?;
        self.record(kind).filter(|record| record.admits(own, now))
    }

    #[must_use]
    pub fn administers(&self, record: &Record) -> bool {
        record.kind() == GroupKind::Personal
            || self
                .own_device()
                .is_some_and(|own| record.is_administrator(own))
    }

    pub fn take(&mut self, told: ToApp) {
        match told {
            ToApp::RecordOfAGroup(part) => self.of_mut(kind_of(part.group)).take(part),
            ToApp::RelayOfAGroup(relay) => {
                self.of_mut(kind_of(relay.group)).relay = Some(relay.standing);
            }
            ToApp::LetIn(devices) => {
                self.let_in = Some(devices.into_iter().map(device_of).collect());
            }
            ToApp::IsOpenToOthers(is_open) => self.is_open = Some(is_open),
            ToApp::Attached(devices) => {
                self.attached = Some(devices.into_iter().map(device_of).collect());
            }
            ToApp::OpenRemovals(told) => {
                self.parts_of_the_removals.extend(told.removals);
                if !told.more_follows {
                    self.removals = Some(std::mem::take(&mut self.parts_of_the_removals));
                }
            }
            ToApp::TrustOnDisk(standing) => self.on_disk = Some(standing),
            ToApp::LogOfAccess(standing) => self.log_of_access = Some(standing),
            ToApp::OwnKeys(keys) => self.own_keys = Some(keys),
            ToApp::NumberForAnAct(_) | ToApp::AnswerToAnAct(_) | ToApp::AnswerToSettingUp(_) => {}
        }
    }
}
