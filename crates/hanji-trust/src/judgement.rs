use crate::card::Card;
use crate::keys::DeviceId;
use crate::rules::{approval_counts, place_holds};
use crate::statement::{Body, Founding, GroupKind, Removal, Statement, StatementId};
use std::collections::{BTreeMap, BTreeSet};

pub const MOST_MEMBERS: usize = 64;

pub type Removals = BTreeMap<DeviceId, BTreeSet<StatementId>>;

type PlaceInTheOrder = (bool, u64, StatementId);

#[derive(Clone, Debug)]
pub struct Reached {
    kind: GroupKind,
    devices: BTreeSet<DeviceId>,
    administrators: BTreeSet<DeviceId>,
}

impl Reached {
    fn from_the_founder(founding: &Founding) -> Self {
        let founder = founding.founder.identity();
        Self {
            kind: founding.kind,
            devices: BTreeSet::from([founder]),
            administrators: match founding.kind {
                GroupKind::Personal => BTreeSet::new(),
                GroupKind::Organisation => BTreeSet::from([founder]),
            },
        }
    }

    pub fn holds(&self, device: DeviceId) -> bool {
        self.devices.contains(&device)
    }

    pub fn is_administrator(&self, device: DeviceId) -> bool {
        self.holds(device) && self.administrators.contains(&device)
    }

    pub fn may_sign(&self, statement: &Statement) -> bool {
        let signer = statement.signer();
        match statement.body() {
            Body::Found(_) => false,
            Body::Approve(_) => match self.kind {
                GroupKind::Personal => self.holds(signer),
                GroupKind::Organisation => self.is_administrator(signer),
            },
            Body::MakeAdministrator(_) | Body::Renew(_) => self.is_administrator(signer),
            Body::Remove(removal) => match self.kind {
                GroupKind::Personal => self.holds(signer),
                GroupKind::Organisation => {
                    self.is_administrator(signer)
                        || (removal.device == signer && self.holds(signer))
                }
            },
            Body::Unknown(_) => self.holds(signer),
        }
    }

    pub fn may_sign_later(&self, statement: &Statement) -> bool {
        match self.kind {
            GroupKind::Personal => !self.holds(statement.signer()),
            GroupKind::Organisation => true,
        }
    }

    fn counts(&self, statement: &Statement, removals: &Removals) -> bool {
        let kept = removals.get(&statement.signer());
        approval_counts(
            self.may_sign(statement),
            kept.is_some(),
            kept.is_some_and(|kept| kept.contains(&statement.identity())),
        )
    }

    fn grow_by(&mut self, statement: &Statement) -> bool {
        match statement.body() {
            Body::Approve(approval) => {
                let device = approval.card.identity();
                let is_new = self.devices.insert(device);
                let is_a_new_administrator = approval.administrator
                    && self.kind == GroupKind::Organisation
                    && self.administrators.insert(device);
                is_new || is_a_new_administrator
            }
            Body::MakeAdministrator(device) => self.administrators.insert(*device),
            Body::Found(_) | Body::Renew(_) | Body::Remove(_) | Body::Unknown(_) => false,
        }
    }
}

pub fn reached_by(founding: &Founding, statements: &[Statement]) -> Reached {
    reached_beside(founding, statements, &Removals::new())
}

fn reached_beside(founding: &Founding, statements: &[Statement], removals: &Removals) -> Reached {
    let mut reached = Reached::from_the_founder(founding);
    loop {
        let mut has_grown = false;
        for statement in statements {
            if reached.counts(statement, removals) && reached.grow_by(statement) {
                has_grown = true;
            }
        }
        if !has_grown {
            return reached;
        }
    }
}

pub fn removals_among(statements: &[Statement], known: &Reached) -> Removals {
    let mut removals = Removals::new();
    for statement in statements {
        if let Body::Remove(removal) = statement.body()
            && known.may_sign(statement)
        {
            narrow(&mut removals, removal);
        }
    }
    removals
}

pub fn narrow(removals: &mut Removals, removal: &Removal) {
    let kept = removal.kept.iter().copied().collect::<BTreeSet<_>>();
    removals
        .entry(removal.device)
        .and_modify(|before| before.retain(|statement| kept.contains(statement)))
        .or_insert(kept);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Standing {
    Stranger,
    Removed,
    NoLongerApproved,
    PlaceEnded,
    BeyondTheBound,
    Member,
}

#[derive(Clone, Debug)]
struct Place {
    in_the_order: PlaceInTheOrder,
    held_from: u64,
}

#[derive(Clone, Debug)]
pub struct Judgement {
    known: Reached,
    approved: Reached,
    removals: Removals,
    places: BTreeMap<DeviceId, Place>,
    newest_of_an_administrator: u64,
}

impl Judgement {
    pub fn of(founding: (&Founding, &Statement), statements: &[Statement]) -> Self {
        let known = reached_by(founding.0, statements);
        let removals = removals_among(statements, &known);
        Self::beside(founding, statements, (known, removals))
    }

    pub fn beside(
        (founding, founded): (&Founding, &Statement),
        statements: &[Statement],
        (known, removals): (Reached, Removals),
    ) -> Self {
        let approved = reached_beside(founding, statements, &removals);
        let mut places = BTreeMap::from([(
            founding.founder.identity(),
            Place {
                in_the_order: in_the_order_of(founded, true),
                held_from: founded.signed_at(),
            },
        )]);
        let mut newest_of_an_administrator = founded.signed_at();
        for statement in statements {
            let counts = match statement.body() {
                Body::Remove(_) => {
                    known.may_sign(statement) && known.is_administrator(statement.signer())
                }
                Body::Found(_)
                | Body::Approve(_)
                | Body::MakeAdministrator(_)
                | Body::Renew(_)
                | Body::Unknown(_) => approved.counts(statement, &removals),
            };
            if counts {
                newest_of_an_administrator = newest_of_an_administrator.max(statement.signed_at());
                hold(&mut places, statement);
            }
        }
        Self {
            known,
            approved,
            removals,
            places,
            newest_of_an_administrator,
        }
    }

    pub const fn known(&self) -> &Reached {
        &self.known
    }

    pub const fn removals(&self) -> &Removals {
        &self.removals
    }

    pub fn counts(&self, statement: &Statement) -> bool {
        self.approved.counts(statement, &self.removals)
    }

    pub fn is_removed(&self, device: DeviceId) -> bool {
        self.removals.contains_key(&device)
    }

    pub fn is_administrator(&self, device: DeviceId) -> bool {
        self.approved.is_administrator(device) && !self.is_removed(device)
    }

    pub fn place_signed_at(&self, device: DeviceId) -> Option<u64> {
        let ends = match self.approved.kind {
            GroupKind::Personal => false,
            GroupKind::Organisation => !self.approved.is_administrator(device),
        };
        self.places
            .get(&device)
            .filter(|_| ends)
            .map(|place| place.held_from)
    }

    fn moment(&self, now: u64) -> u64 {
        match self.approved.kind {
            GroupKind::Personal => now,
            GroupKind::Organisation => now.max(self.newest_of_an_administrator),
        }
    }

    fn holds_a_place(&self, device: DeviceId, now: u64) -> bool {
        self.approved.holds(device)
            && !self.is_removed(device)
            && self
                .place_signed_at(device)
                .is_none_or(|signed_at| place_holds(signed_at, self.moment(now)))
    }

    pub fn members_at(&self, now: u64) -> Vec<DeviceId> {
        let mut members = self
            .places
            .iter()
            .filter(|(device, _)| self.holds_a_place(**device, now))
            .map(|(device, place)| (place.in_the_order, *device))
            .collect::<Vec<_>>();
        members.sort_unstable();
        members.truncate(MOST_MEMBERS);
        members.into_iter().map(|(_, device)| device).collect()
    }

    pub fn standing_at(&self, device: DeviceId, now: u64) -> Standing {
        if self.is_removed(device) {
            Standing::Removed
        } else if !self.known.holds(device) {
            Standing::Stranger
        } else if !self.approved.holds(device) {
            Standing::NoLongerApproved
        } else if !self.holds_a_place(device, now) {
            Standing::PlaceEnded
        } else if self.members_at(now).contains(&device) {
            Standing::Member
        } else {
            Standing::BeyondTheBound
        }
    }
}

const fn in_the_order_of(statement: &Statement, founds: bool) -> PlaceInTheOrder {
    let (signed_at, identity) = statement.place_in_time();
    (!founds, signed_at, identity)
}

fn hold(places: &mut BTreeMap<DeviceId, Place>, statement: &Statement) {
    match statement.body() {
        Body::Approve(approval) => {
            let in_the_order = in_the_order_of(statement, false);
            places
                .entry(approval.card.identity())
                .and_modify(|place| {
                    place.in_the_order = place.in_the_order.min(in_the_order);
                    place.held_from = place.held_from.max(statement.signed_at());
                })
                .or_insert(Place {
                    in_the_order,
                    held_from: statement.signed_at(),
                });
        }
        Body::Renew(devices) => {
            for device in devices {
                places
                    .entry(*device)
                    .and_modify(|place| {
                        place.held_from = place.held_from.max(statement.signed_at());
                    })
                    .or_insert(Place {
                        in_the_order: (true, u64::MAX, statement.identity()),
                        held_from: statement.signed_at(),
                    });
            }
        }
        Body::Found(_) | Body::MakeAdministrator(_) | Body::Remove(_) | Body::Unknown(_) => {}
    }
}

pub fn card_in(statement: &Statement) -> Option<&Card> {
    match statement.body() {
        Body::Approve(approval) => Some(&approval.card),
        Body::Found(_)
        | Body::MakeAdministrator(_)
        | Body::Renew(_)
        | Body::Remove(_)
        | Body::Unknown(_) => None,
    }
}
