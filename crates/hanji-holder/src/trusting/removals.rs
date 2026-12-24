use std::collections::{BTreeMap, BTreeSet};

use hanji_protocol::trust::{DeviceIdentity, OpenRemoval, StatementIdentity};
use hanji_trust::bytes::{Unreadable, array_at_the_start, yes_or_no_at_the_start};
use hanji_trust::{Body, DeviceId, GroupKind, Record, Statement, StatementId, Trust};

#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct WhoHasIt {
    is_at_the_relay: bool,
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

fn records_of(trust: &Trust) -> impl Iterator<Item = &Record> {
    [GroupKind::Personal, GroupKind::Organisation]
        .into_iter()
        .filter_map(|kind| trust.record(kind))
}

impl Removals {
    pub fn read(bytes: &[u8]) -> Result<Self, Unreadable> {
        let mut known = BTreeMap::new();
        let mut rest = bytes;
        while !rest.is_empty() {
            let (statement, after) = array_at_the_start(rest)?;
            let (is_at_the_relay, after) = yes_or_no_at_the_start(after)?;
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
                    is_at_the_relay,
                    told_by,
                },
            );
            rest = after;
        }
        Ok(Self { known })
    }

    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for (statement, who) in &self.known {
            let count = u16::try_from(who.told_by.len()).unwrap_or(u16::MAX);
            bytes.extend(statement.bytes());
            bytes.push(u8::from(who.is_at_the_relay));
            bytes.extend(count.to_be_bytes());
            bytes.extend(
                who.told_by
                    .iter()
                    .take(usize::from(count))
                    .flat_map(DeviceId::bytes),
            );
        }
        bytes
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

    pub fn came_with_the_record_of(&mut self, record: &Record) {
        for (statement, _) in removals_in(record.statements()) {
            self.known
                .entry(statement.identity())
                .or_default()
                .is_at_the_relay = true;
        }
    }

    pub fn the_relay_got(&mut self, statement: StatementId) -> bool {
        self.known
            .get_mut(&statement)
            .is_some_and(|who| !std::mem::replace(&mut who.is_at_the_relay, true))
    }

    pub fn a_member_told(&mut self, member: DeviceId, statement: StatementId) -> bool {
        self.known
            .get_mut(&statement)
            .is_some_and(|who| who.told_by.insert(member))
    }

    fn relay_lacks(&self, statement: &Statement) -> bool {
        self.known
            .get(&statement.identity())
            .is_none_or(|who| !who.is_at_the_relay)
    }

    #[must_use]
    pub fn hold_one_for_the_relay(&self, own: DeviceId, record: &Record) -> bool {
        removals_in(record.statements())
            .any(|(statement, _)| statement.signer() == own && self.relay_lacks(statement))
    }

    #[must_use]
    pub fn open_ones(&self, trust: &Trust, now: u64) -> Vec<OpenRemoval> {
        let own = trust.own_identity();
        records_of(trust)
            .filter(|record| record.removal_of(own).is_none())
            .flat_map(|record| self.open_ones_of(record, (own, now)))
            .collect()
    }

    fn open_ones_of(&self, record: &Record, (own, now): (DeviceId, u64)) -> Vec<OpenRemoval> {
        let members = record.members_at(now);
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
                    .map(|member| member.device)
                    .filter(|device| !has_it(*device))
                    .map(|device| DeviceIdentity(*device.bytes()))
                    .collect::<Vec<_>>();
                let relay_lacks_it = self.relay_lacks(statement);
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
