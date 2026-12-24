use crate::judgement::{Judgement, narrow};
use crate::keys::DeviceId;
use crate::record::Record;
use crate::statement::{Body, Removal, Statement, StatementId};
use std::collections::BTreeSet;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Trusted {
    LetIn {
        device: DeviceId,
        as_administrator: bool,
    },
    Renewed(Vec<DeviceId>),
    MadeAdministrator(DeviceId),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EntryOfARemoval {
    pub statement: StatementId,
    pub signed_at: u64,
    pub trusted: Trusted,
    pub goes_with_it: Vec<DeviceId>,
}

impl Record {
    #[must_use]
    pub fn entries_of_a_removal(&self, device: DeviceId, now: u64) -> Vec<EntryOfARemoval> {
        let signed = self
            .statements()
            .iter()
            .filter(|statement| statement.signer() == device && self.judgement().counts(statement))
            .filter_map(|statement| {
                trusted_by(statement)
                    .filter(|trusted| self.names_a_device_that_stays(trusted))
                    .map(|trusted| (statement, trusted))
            })
            .collect::<Vec<_>>();
        let every_one = signed
            .iter()
            .map(|(statement, _)| statement.identity())
            .collect::<Vec<_>>();
        let staying = self.members_after(
            &Removal {
                device,
                kept: every_one.clone(),
            },
            now,
        );
        signed
            .into_iter()
            .map(|(statement, trusted)| {
                let removal = Removal {
                    device,
                    kept: every_one
                        .iter()
                        .copied()
                        .filter(|kept| *kept != statement.identity())
                        .collect(),
                };
                let without_it = self
                    .members_after(&removal, now)
                    .into_iter()
                    .collect::<BTreeSet<_>>();
                EntryOfARemoval {
                    statement: statement.identity(),
                    signed_at: statement.signed_at(),
                    goes_with_it: staying
                        .iter()
                        .copied()
                        .filter(|member| !without_it.contains(member) && !names(&trusted, *member))
                        .collect(),
                    trusted,
                }
            })
            .collect()
    }

    #[must_use]
    pub fn members_after(&self, removal: &Removal, now: u64) -> Vec<DeviceId> {
        let mut removals = self.judgement().removals().clone();
        narrow(&mut removals, removal);
        Judgement::beside(
            (self.founding(), self.founded()),
            self.statements(),
            (self.judgement().known().clone(), removals),
        )
        .members_at(now)
    }

    fn names_a_device_that_stays(&self, trusted: &Trusted) -> bool {
        let is_there = |device: &DeviceId| !self.judgement().is_removed(*device);
        match trusted {
            Trusted::LetIn { device, .. } | Trusted::MadeAdministrator(device) => is_there(device),
            Trusted::Renewed(devices) => devices.iter().any(is_there),
        }
    }
}

fn trusted_by(statement: &Statement) -> Option<Trusted> {
    match statement.body() {
        Body::Approve(approval) => Some(Trusted::LetIn {
            device: approval.card.identity(),
            as_administrator: approval.administrator,
        }),
        Body::Renew(devices) => Some(Trusted::Renewed(devices.clone())),
        Body::MakeAdministrator(device) => Some(Trusted::MadeAdministrator(*device)),
        Body::Found(_) | Body::Remove(_) | Body::Unknown(_) => None,
    }
}

fn names(trusted: &Trusted, member: DeviceId) -> bool {
    match trusted {
        Trusted::LetIn { device, .. } | Trusted::MadeAdministrator(device) => *device == member,
        Trusted::Renewed(devices) => devices.contains(&member),
    }
}
