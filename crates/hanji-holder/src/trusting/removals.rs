use std::collections::{BTreeMap, BTreeSet};

use hanji_protocol::relay::RelayHost;
use hanji_protocol::trust::{DeviceIdentity, OpenRemoval, StatementIdentity};
use hanji_trust::bytes::{
    Unreadable, array_at_the_start, counted_at_the_start, with_its_length, yes_or_no_at_the_start,
};
use hanji_trust::{Body, DeviceId, GroupKind, Record, Statement, StatementId, Trust};

#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct WhoHasIt {
    at_the_relay: Option<RelayHost>,
    told_by: BTreeSet<DeviceId>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Removals {
    known: BTreeMap<StatementId, WhoHasIt>,
}

fn removed_by(statement: &Statement) -> Option<DeviceId> {
    match statement.body() {
        Body::Remove(removal) => Some(removal.device),
        Body::Found(_)
        | Body::Approve(_)
        | Body::MakeAdministrator(_)
        | Body::Renew(_)
        | Body::Unknown(_) => None,
    }
}

pub fn removals_in(statements: &[Statement]) -> impl Iterator<Item = (&Statement, DeviceId)> {
    statements
        .iter()
        .filter_map(|statement| removed_by(statement).map(|device| (statement, device)))
}

#[derive(Clone, Copy)]
enum FormOfAMark {
    YesOrNo,
    NameOfTheRelay,
}

impl FormOfAMark {
    fn read_at_the_start(self, bytes: &[u8]) -> Result<(Option<RelayHost>, &[u8]), Unreadable> {
        match self {
            Self::YesOrNo => yes_or_no_at_the_start(bytes).map(|(_, rest)| (None, rest)),
            Self::NameOfTheRelay => {
                let (host, rest) = counted_at_the_start(bytes)?;
                Ok((RelayHost::named_by(&String::from_utf8_lossy(host)), rest))
            }
        }
    }
}

fn records_of(trust: &Trust) -> impl Iterator<Item = &Record> {
    [GroupKind::Personal, GroupKind::Organization]
        .into_iter()
        .filter_map(|kind| trust.record(kind))
}

impl Removals {
    pub fn read(bytes: &[u8]) -> Result<Self, Unreadable> {
        Self::read_with(FormOfAMark::NameOfTheRelay, bytes)
    }

    pub fn read_from_before_a_mark_had_a_name(bytes: &[u8]) -> Result<Self, Unreadable> {
        Self::read_with(FormOfAMark::YesOrNo, bytes)
    }

    fn read_with(mark: FormOfAMark, bytes: &[u8]) -> Result<Self, Unreadable> {
        let mut known = BTreeMap::new();
        let mut rest = bytes;
        while !rest.is_empty() {
            let (statement, after) = array_at_the_start(rest)?;
            let (at_the_relay, after) = mark.read_at_the_start(after)?;
            let (count, mut after) = array_at_the_start(after)?;
            let mut told_by = BTreeSet::new();
            for _ in 0..u16::from_be_bytes(count) {
                let (device, others) = array_at_the_start(after)?;
                told_by.insert(DeviceId::from_bytes(device));
                after = others;
            }
            known.insert(
                StatementId::from_bytes(statement),
                WhoHasIt {
                    at_the_relay,
                    told_by,
                },
            );
            rest = after;
        }
        Ok(Self { known })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, Unreadable> {
        let mut bytes = Vec::new();
        for (statement, who) in &self.known {
            let count = u16::try_from(who.told_by.len()).unwrap_or(u16::MAX);
            bytes.extend(statement.bytes());
            let host = who.at_the_relay.as_ref().map_or("", RelayHost::as_written);
            bytes.extend(with_its_length(host.as_bytes())?);
            bytes.extend(count.to_be_bytes());
            bytes.extend(
                who.told_by
                    .iter()
                    .take(usize::from(count))
                    .flat_map(DeviceId::bytes),
            );
        }
        Ok(bytes)
    }

    pub fn follow(&mut self, trust: &Trust) {
        let mut before = std::mem::take(&mut self.known);
        for record in records_of(trust) {
            for (statement, _) in removals_in(record.statements()) {
                let identity = statement.identity();
                self.known
                    .insert(identity, before.remove(&identity).unwrap_or_default());
            }
        }
    }

    pub fn came_with_the_record_of(&mut self, record: &Record, relay: Option<&RelayHost>) {
        for (statement, _) in removals_in(record.statements()) {
            self.known
                .entry(statement.identity())
                .or_default()
                .at_the_relay = relay.cloned();
        }
    }

    pub fn the_relay_got(&mut self, statement: StatementId, relay: Option<&RelayHost>) -> bool {
        self.known.get_mut(&statement).is_some_and(|who| {
            let is_new = who.at_the_relay.as_ref() != relay;
            who.at_the_relay = relay.cloned();
            is_new
        })
    }

    pub fn a_member_told(&mut self, member: DeviceId, statement: StatementId) -> bool {
        self.known
            .get_mut(&statement)
            .is_some_and(|who| who.told_by.insert(member))
    }

    fn relay_lacks(
        &self,
        statement: &Statement,
        (own, relay): (DeviceId, Option<&RelayHost>),
    ) -> bool {
        let at_a_relay = self
            .known
            .get(&statement.identity())
            .and_then(|who| who.at_the_relay.as_ref());
        match (at_a_relay, relay) {
            (None, _) => true,
            (Some(at), Some(relay)) => statement.signer() == own && at != relay,
            (Some(_), None) => false,
        }
    }

    #[must_use]
    pub fn hold_one_for_the_relay(
        &self,
        record: &Record,
        seen: (DeviceId, Option<&RelayHost>),
    ) -> bool {
        removals_in(record.statements())
            .any(|(statement, _)| statement.signer() == seen.0 && self.relay_lacks(statement, seen))
    }

    #[must_use]
    pub fn open_ones(
        &self,
        trust: &Trust,
        (relay, now): (Option<&RelayHost>, u64),
    ) -> Vec<OpenRemoval> {
        let seen = (trust.own_identity(), relay);
        records_of(trust)
            .flat_map(|record| {
                let members = if record.removal_of(seen.0).is_none() {
                    record
                        .members_at(now)
                        .iter()
                        .map(|member| member.device)
                        .collect()
                } else {
                    Vec::new()
                };
                self.open_ones_of(record, (&members, seen))
            })
            .collect()
    }

    fn open_ones_of(
        &self,
        record: &Record,
        (members, seen): (&[DeviceId], (DeviceId, Option<&RelayHost>)),
    ) -> Vec<OpenRemoval> {
        let (own, _) = seen;
        removals_in(record.statements())
            .filter_map(|(statement, removed)| {
                let has_it = |device: DeviceId| {
                    [own, statement.signer(), removed].contains(&device)
                        || self
                            .known
                            .get(&statement.identity())
                            .is_some_and(|who| who.told_by.contains(&device))
                };
                let members_that_did_not_tell = members
                    .iter()
                    .filter(|device| !has_it(**device))
                    .map(|device| DeviceIdentity(*device.bytes()))
                    .collect::<Vec<_>>();
                let relay_lacks_it = self.relay_lacks(statement, seen);
                let is_open = !members_that_did_not_tell.is_empty()
                    || (relay_lacks_it && statement.signer() == own);
                is_open.then(|| OpenRemoval {
                    statement: StatementIdentity(*statement.identity().bytes()),
                    removed: DeviceIdentity(*removed.bytes()),
                    is_at_the_relay: !relay_lacks_it,
                    members_that_did_not_tell,
                })
            })
            .collect()
    }
}
