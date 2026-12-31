use crate::act::{Act, Narrowing, Refusal, SignedAct, Widening};
use crate::card::Card;
use crate::judgement::{MOST_MEMBERS, Standing};
use crate::keys::{DeviceId, Keys};
use crate::list::List;
use crate::names::is_allowed;
use crate::record::{
    MOST_STATEMENTS, MOST_STATEMENTS_THAT_REMOVE_NOTHING, NewerVersion, NotARecord, Record,
    removes_a_device,
};
use crate::rules::{Asked, InTheOrganization, InThePersonalGroup, may_open};
use crate::statement::{Body, Founding, GroupId, GroupKind, Statement, StatementId};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Moment {
    pub now: u64,
    pub number_is_valid: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Way {
    pub group: GroupId,
    pub device: DeviceId,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    Open,
    NotLetIn,
    NotAMember,
    Nothing,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Files {
    pub personal: Option<Vec<u8>>,
    pub organization: Option<Vec<u8>>,
    pub list: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct Trust {
    own: Keys,
    personal: Option<Record>,
    organization: Option<Record>,
    list: List,
}

impl Trust {
    #[must_use]
    pub fn of_a_new_device(own: Keys) -> Self {
        Self {
            own,
            personal: None,
            organization: None,
            list: List::default(),
        }
    }

    pub fn restored(own: Keys, files: &Files) -> Result<Self, NotARecord> {
        Ok(Self {
            personal: record_in(files.personal.as_deref(), GroupKind::Personal)?,
            organization: record_in(files.organization.as_deref(), GroupKind::Organization)?,
            list: List::read(&files.list, own.approval()),
            own,
        })
    }

    #[must_use]
    pub fn files(&self) -> Files {
        Files {
            personal: self.personal.as_ref().map(Record::to_bytes),
            organization: self.organization.as_ref().map(Record::to_bytes),
            list: self.list.to_bytes(),
        }
    }

    #[must_use]
    pub fn own_identity(&self) -> DeviceId {
        self.own.identity()
    }

    #[must_use]
    pub const fn list(&self) -> &List {
        &self.list
    }

    #[must_use]
    pub const fn record(&self, kind: GroupKind) -> Option<&Record> {
        match kind {
            GroupKind::Personal => self.personal.as_ref(),
            GroupKind::Organization => self.organization.as_ref(),
        }
    }

    const fn place_of(&mut self, kind: GroupKind) -> &mut Option<Record> {
        match kind {
            GroupKind::Personal => &mut self.personal,
            GroupKind::Organization => &mut self.organization,
        }
    }

    #[must_use]
    pub fn record_of(&self, group: GroupId) -> Option<&Record> {
        [&self.personal, &self.organization]
            .into_iter()
            .flatten()
            .find(|record| record.group() == group)
    }

    #[must_use]
    pub fn card_on(&self, way: Way) -> Option<&Card> {
        self.record_of(way.group)?.card_of(way.device)
    }

    pub fn take(&mut self, statements: Vec<Statement>, now: u64) -> Vec<StatementId> {
        self.end_entries_without_a_place(now);
        let (of_the_personal_group, others): (Vec<_>, Vec<_>) =
            statements.into_iter().partition(|statement| {
                self.personal
                    .as_ref()
                    .is_some_and(|record| record.group() == statement.group())
            });
        let mut taken = Vec::new();
        if let Some(record) = &mut self.personal {
            taken.extend(record.take(of_the_personal_group));
        }
        if let Some(record) = &mut self.organization {
            taken.extend(record.take(others));
        }
        self.end_entries_without_a_place(now);
        taken
    }

    pub fn end_entries_without_a_place(&mut self, now: u64) -> Vec<DeviceId> {
        let ended = self
            .list
            .devices()
            .into_iter()
            .filter(|device| {
                !self
                    .organization
                    .as_ref()
                    .is_some_and(|record| record.admits(*device, now))
            })
            .collect::<Vec<_>>();
        for device in &ended {
            self.list.take_off(*device);
        }
        ended
    }

    pub fn after(&self, act: &Act, moment: Moment) -> Result<Self, Refusal> {
        let mut next = self.clone();
        next.end_entries_without_a_place(moment.now);
        match act {
            Act::State(statement) => next.state(statement, moment)?,
            Act::Widen(act) => next.widen(act, moment)?,
            Act::Narrow(Narrowing::TurnOff) => next.list.turn_off(),
            Act::Narrow(Narrowing::TakeOff(device)) => next.list.take_off(*device),
            Act::Narrow(Narrowing::EndChannel(_)) => {}
        }
        Ok(next)
    }

    fn widen(&mut self, act: &SignedAct, moment: Moment) -> Result<(), Refusal> {
        is_in_force(act.is_signed_by(self.own.approval()), moment)?;
        match &act.widening {
            Widening::TurnOn => self.list.add(act.clone()),
            Widening::LetIn(device) => {
                let is_a_member = self
                    .organization
                    .as_ref()
                    .is_some_and(|record| record.admits(*device, moment.now));
                if !is_a_member {
                    return Err(Refusal::NotAMember);
                }
                self.list.add(act.clone());
            }
            Widening::Join(bytes) => {
                self.join(bytes, moment.now)?;
            }
            Widening::JoinAndTurnOn(bytes) => match self.join(bytes, moment.now)? {
                GroupKind::Personal => self.list.add(act.clone()),
                GroupKind::Organization => return Err(Refusal::RecordNotValid),
            },
        }
        Ok(())
    }

    fn join(&mut self, bytes: &[u8], now: u64) -> Result<GroupKind, Refusal> {
        let Ok(record) = Record::read(bytes) else {
            return Err(Refusal::RecordNotValid);
        };
        if !record.admits(self.own.identity(), now) {
            return Err(Refusal::RecordNotValid);
        }
        let kind = record.kind();
        self.enter(record)?;
        match kind {
            GroupKind::Personal => self.list.turn_off(),
            GroupKind::Organization => {}
        }
        Ok(kind)
    }

    fn enter(&mut self, record: Record) -> Result<(), Refusal> {
        let place = self.place_of(record.kind());
        if place.is_some() {
            return Err(Refusal::AlreadyInAGroup);
        }
        *place = Some(record);
        Ok(())
    }

    fn state(&mut self, statement: &Statement, moment: Moment) -> Result<(), Refusal> {
        let own = self.own.identity();
        let is_signed = statement.signer() == own && statement.is_signed_by(self.own.approval());
        is_in_force(is_signed, moment)?;
        if let Body::Found(founding) = statement.body() {
            return self.found(founding, statement);
        }
        let record = [&mut self.personal, &mut self.organization]
            .into_iter()
            .flatten()
            .find(|record| record.group() == statement.group())
            .ok_or(Refusal::NotAllowedToSign)?;
        may_be_stated(record, statement, moment.now)?;
        record.take(vec![statement.clone()]);
        self.end_entries_without_a_place(moment.now);
        Ok(())
    }

    fn found(&mut self, founding: &Founding, statement: &Statement) -> Result<(), Refusal> {
        let Ok(record) = Record::founded_by(statement.clone()) else {
            return Err(Refusal::NotSigned);
        };
        self.enter(record)?;
        let names_are_allowed = is_allowed(founding.founder.name())
            && match founding.kind {
                GroupKind::Personal => true,
                GroupKind::Organization => is_allowed(&founding.name),
            };
        if names_are_allowed {
            Ok(())
        } else {
            Err(Refusal::NameNotAllowed)
        }
    }

    #[must_use]
    pub fn answer_to(&self, way: Way, now: u64) -> Answer {
        let takes_channels = self
            .record_of(way.group)
            .is_some_and(|record| self.takes_channels_of(record, now));
        let is_known = self.card_on(way).is_some();
        if !self.list.is_open_to_others() || !takes_channels || !is_known {
            return Answer::Nothing;
        }
        let personal = self.place_in_the_personal_group(way.device, now);
        let organization = self.place_in_the_organization(way.device, now);
        if may_open(Asked::WithProof, personal, organization) {
            Answer::Open
        } else if personal != InThePersonalGroup::Removed
            && organization == InTheOrganization::NotLetIn
        {
            Answer::NotLetIn
        } else {
            Answer::NotAMember
        }
    }

    #[must_use]
    pub fn takes_channels_of(&self, record: &Record, now: u64) -> bool {
        record.newer_version() != NewerVersion::NeededToGoOn
            && record.admits(self.own.identity(), now)
    }

    fn place_in_the_personal_group(&self, device: DeviceId, now: u64) -> InThePersonalGroup {
        let Some(record) = &self.personal else {
            return InThePersonalGroup::Stranger;
        };
        match record.standing_at(device, now) {
            Standing::Removed => InThePersonalGroup::Removed,
            Standing::Member if self.takes_channels_of(record, now) => InThePersonalGroup::Member,
            Standing::Member
            | Standing::Stranger
            | Standing::NoLongerApproved
            | Standing::PlaceEnded
            | Standing::BeyondTheBound => InThePersonalGroup::Stranger,
        }
    }

    fn place_in_the_organization(&self, device: DeviceId, now: u64) -> InTheOrganization {
        let Some(record) = &self.organization else {
            return InTheOrganization::Stranger;
        };
        match record.standing_at(device, now) {
            Standing::Member if self.takes_channels_of(record, now) => {
                if self.list.holds(device) {
                    InTheOrganization::LetIn
                } else {
                    InTheOrganization::NotLetIn
                }
            }
            Standing::PlaceEnded => InTheOrganization::PlaceEnded,
            Standing::Member
            | Standing::Stranger
            | Standing::Removed
            | Standing::NoLongerApproved
            | Standing::BeyondTheBound => InTheOrganization::Stranger,
        }
    }
}

fn record_in(file: Option<&[u8]>, kind: GroupKind) -> Result<Option<Record>, NotARecord> {
    let record = file.map(Record::read).transpose()?;
    if record.as_ref().is_some_and(|record| record.kind() != kind) {
        return Err(NotARecord::OfTheOtherKind);
    }
    Ok(record)
}

const fn is_in_force(is_signed: bool, moment: Moment) -> Result<(), Refusal> {
    if !is_signed {
        Err(Refusal::NotSigned)
    } else if !moment.number_is_valid {
        Err(Refusal::NumberNotValid)
    } else {
        Ok(())
    }
}

fn may_be_stated(record: &Record, statement: &Statement, now: u64) -> Result<(), Refusal> {
    let is_unknown = matches!(statement.body(), Body::Unknown(_));
    if is_unknown
        || !record.admits(statement.signer(), now)
        || !record.judgement().known().may_sign(statement)
    {
        return Err(Refusal::NotAllowedToSign);
    }
    let named = devices_named_by(statement.body());
    let has_to_be_known = !matches!(statement.body(), Body::Approve(_));
    if has_to_be_known && named.iter().any(|device| record.card_of(*device).is_none()) {
        return Err(Refusal::NotAMember);
    }
    if named
        .iter()
        .any(|device| record.standing_at(*device, now) == Standing::Removed)
    {
        return Err(Refusal::DeviceWasRemoved);
    }
    if let Body::Approve(approval) = statement.body() {
        if !is_allowed(approval.card.name()) {
            return Err(Refusal::NameNotAllowed);
        }
        let members = record.members_at(now);
        let is_there = members
            .iter()
            .any(|member| member.device == approval.card.identity());
        if members.len() >= MOST_MEMBERS && !is_there {
            return Err(Refusal::GroupIsFull);
        }
    }
    let most = if removes_a_device(statement) {
        MOST_STATEMENTS
    } else {
        MOST_STATEMENTS_THAT_REMOVE_NOTHING
    };
    if record.count_of_statements() >= most {
        return Err(Refusal::RecordIsFull);
    }
    Ok(())
}

fn devices_named_by(body: &Body) -> Vec<DeviceId> {
    match body {
        Body::Approve(approval) => vec![approval.card.identity()],
        Body::MakeAdministrator(device) => vec![*device],
        Body::Renew(devices) => devices.clone(),
        Body::Remove(removal) => vec![removal.device],
        Body::Found(_) | Body::Unknown(_) => Vec::new(),
    }
}
