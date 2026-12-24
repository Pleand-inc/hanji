use crate::card::Card;
use crate::judgement::{Judgement, Reached, Standing, card_in, reached_by};
use crate::keys::{DeviceId, Keys};
use crate::names::{are_the_same, in_the_form_that_is_compared, shown};
use crate::statement::{
    Body, Founding, GroupId, GroupKind, Statement, StatementId, bytes_of_statements, statements_in,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

pub const MOST_STATEMENTS: usize = 1_024;
pub const MOST_STATEMENTS_THAT_REMOVE_NOTHING: usize = 768;

const THE_FOUNDING: usize = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotARecord {
    NothingFoundsIt,
    TheFoundingIsNotSigned,
    OfTheOtherKind,
}

impl fmt::Display for NotARecord {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NothingFoundsIt => "no statement founds the group",
            Self::TheFoundingIsNotSigned => "the founder did not sign the founding",
            Self::OfTheOtherKind => "the record is of the other kind of group",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NewerVersion {
    NotNeeded,
    Offered,
    NeededToGoOn,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Member {
    pub device: DeviceId,
    pub administrator: bool,
    pub place_signed_at: Option<u64>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NameOfANewDevice {
    pub shown: String,
    pub is_taken: bool,
}

#[derive(Clone, Debug)]
struct Waiting {
    statement: Statement,
    signature_holds: bool,
}

enum Look {
    Takes,
    Waits { signature_holds: bool },
    Drops,
}

#[derive(Clone, Debug)]
pub struct Record {
    founding: Founding,
    founded: Statement,
    statements: Vec<Statement>,
    of_unknown_kinds: Vec<Statement>,
    waiting: VecDeque<Waiting>,
    judgement: Judgement,
}

impl Record {
    pub fn founded_by(founded: Statement) -> Result<Self, NotARecord> {
        let Body::Found(founding) = founded.body() else {
            return Err(NotARecord::NothingFoundsIt);
        };
        if !founded.is_signed_by(founding.founder.keys().approval()) {
            return Err(NotARecord::TheFoundingIsNotSigned);
        }
        let founding = founding.clone();
        Ok(Self {
            judgement: Judgement::of((&founding, &founded), &[]),
            founding,
            founded,
            statements: Vec::new(),
            of_unknown_kinds: Vec::new(),
            waiting: VecDeque::new(),
        })
    }

    pub fn of(statements: Vec<Statement>) -> Result<Self, NotARecord> {
        let founded = statements
            .iter()
            .find(|statement| {
                matches!(statement.body(), Body::Found(founding) if founding.has_the_name_it_needs())
            })
            .cloned()
            .ok_or(NotARecord::NothingFoundsIt)?;
        let mut record = Self::founded_by(founded)?;
        record.take(statements);
        Ok(record)
    }

    pub fn read(bytes: &[u8]) -> Result<Self, NotARecord> {
        Self::of(statements_in(bytes))
    }

    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        bytes_of_statements(&self.to_give())
    }

    #[must_use]
    pub fn to_give(&self) -> Vec<Statement> {
        std::iter::once(&self.founded)
            .chain(&self.statements)
            .chain(&self.of_unknown_kinds)
            .cloned()
            .collect()
    }

    #[must_use]
    pub const fn group(&self) -> GroupId {
        self.founded.group()
    }

    #[must_use]
    pub const fn founding(&self) -> &Founding {
        &self.founding
    }

    #[must_use]
    pub const fn kind(&self) -> GroupKind {
        self.founding.kind
    }

    #[must_use]
    pub fn statements(&self) -> &[Statement] {
        &self.statements
    }

    #[must_use]
    pub const fn count_of_statements(&self) -> usize {
        THE_FOUNDING + self.statements.len()
    }

    #[must_use]
    pub fn count_of_waiting(&self) -> usize {
        self.waiting.len()
    }

    #[must_use]
    pub fn newer_version(&self) -> NewerVersion {
        if self.of_unknown_kinds.iter().any(holds_a_device_up) {
            NewerVersion::NeededToGoOn
        } else if self.of_unknown_kinds.is_empty() {
            NewerVersion::NotNeeded
        } else {
            NewerVersion::Offered
        }
    }

    pub(crate) const fn judgement(&self) -> &Judgement {
        &self.judgement
    }

    pub(crate) const fn founded(&self) -> &Statement {
        &self.founded
    }

    #[must_use]
    pub fn members_at(&self, now: u64) -> Vec<Member> {
        self.judgement
            .members_at(now)
            .into_iter()
            .map(|device| Member {
                device,
                administrator: self.judgement.is_administrator(device),
                place_signed_at: self.judgement.place_signed_at(device),
            })
            .collect()
    }

    #[must_use]
    pub fn administrators_at(&self, now: u64) -> Vec<DeviceId> {
        self.members_at(now)
            .into_iter()
            .filter(|member| member.administrator)
            .map(|member| member.device)
            .collect()
    }

    #[must_use]
    pub fn standing_at(&self, device: DeviceId, now: u64) -> Standing {
        self.judgement.standing_at(device, now)
    }

    #[must_use]
    pub fn admits(&self, device: DeviceId, now: u64) -> bool {
        self.standing_at(device, now) == Standing::Member
    }

    #[must_use]
    pub fn is_administrator(&self, device: DeviceId) -> bool {
        self.judgement.is_administrator(device)
    }

    #[must_use]
    pub fn removal_of(&self, device: DeviceId) -> Option<&Statement> {
        self.statements
            .iter()
            .find(|statement| match statement.body() {
                Body::Remove(removal) => removal.device == device,
                Body::Found(_)
                | Body::Approve(_)
                | Body::MakeAdministrator(_)
                | Body::Renew(_)
                | Body::Unknown(_) => false,
            })
    }

    pub(crate) fn cards(&self) -> impl Iterator<Item = &Card> {
        std::iter::once(&self.founding.founder).chain(self.statements.iter().filter_map(card_in))
    }

    #[must_use]
    pub fn card_of(&self, device: DeviceId) -> Option<&Card> {
        self.cards().find(|card| card.identity() == device)
    }

    #[must_use]
    pub fn names_another_device_under(&self, keys: &Keys) -> bool {
        self.cards()
            .any(|card| card.keys() != keys && card.keys().shares_a_key_with(keys))
    }

    #[must_use]
    pub fn names(&self) -> BTreeMap<DeviceId, String> {
        let mut names = BTreeMap::new();
        let mut of_one_name = BTreeMap::<String, usize>::new();
        for card in self.cards() {
            let device = card.identity();
            names.entry(device).or_insert_with(|| {
                let number = of_one_name
                    .entry(in_the_form_that_is_compared(card.name()))
                    .and_modify(|number| *number += 1)
                    .or_insert(1);
                numbered(card.name(), *number)
            });
        }
        names
    }

    #[must_use]
    pub fn name_of_a_new_device(&self, card: &Card) -> NameOfANewDevice {
        let mut others = BTreeSet::new();
        for other in self.cards() {
            if are_the_same(other.name(), card.name()) {
                others.insert(other.identity());
            }
        }
        match self.names().remove(&card.identity()) {
            Some(shown) => NameOfANewDevice {
                shown,
                is_taken: others.len() > 1,
            },
            None => NameOfANewDevice {
                shown: numbered(card.name(), others.len() + 1),
                is_taken: !others.is_empty(),
            },
        }
    }

    pub fn take(&mut self, arriving: Vec<Statement>) -> Vec<StatementId> {
        let before = self.held();
        self.let_wait(arriving);
        self.look_again_until_nothing_moves();
        self.keep_the_bounds();
        self.statements.sort_by_key(Statement::place_in_time);
        self.judgement = Judgement::of((&self.founding, &self.founded), &self.statements);
        self.held().difference(&before).copied().collect()
    }

    fn held(&self) -> BTreeSet<StatementId> {
        std::iter::once(&self.founded)
            .chain(&self.statements)
            .chain(&self.of_unknown_kinds)
            .map(Statement::identity)
            .collect()
    }

    fn let_wait(&mut self, arriving: Vec<Statement>) {
        let mut held = self.held();
        held.extend(self.waiting.iter().map(|one| one.statement.identity()));
        for statement in arriving {
            if statement.group() == self.group() && held.insert(statement.identity()) {
                self.waiting.push_back(Waiting {
                    statement,
                    signature_holds: false,
                });
            }
        }
    }

    fn look_again_until_nothing_moves(&mut self) {
        loop {
            let known = reached_by(&self.founding, &self.statements);
            let keys = self.keys_of_the_known();
            let count_before = self.waiting.len();
            for one in std::mem::take(&mut self.waiting) {
                match look_at(&one, &known, keys.get(&one.statement.signer())) {
                    Look::Takes => match one.statement.body() {
                        Body::Unknown(_) => self.of_unknown_kinds.push(one.statement),
                        Body::Found(_)
                        | Body::Approve(_)
                        | Body::MakeAdministrator(_)
                        | Body::Renew(_)
                        | Body::Remove(_) => self.statements.push(one.statement),
                    },
                    Look::Waits { signature_holds } => self.waiting.push_back(Waiting {
                        signature_holds,
                        ..one
                    }),
                    Look::Drops => {}
                }
            }
            if self.waiting.len() == count_before {
                return;
            }
        }
    }

    fn keys_of_the_known(&self) -> BTreeMap<DeviceId, Keys> {
        self.cards()
            .map(|card| (card.identity(), *card.keys()))
            .collect()
    }

    fn keep_the_bounds(&mut self) {
        while self.drop_what_was_signed_last() {
            let known = reached_by(&self.founding, &self.statements);
            let (kept, without_a_signer) = std::mem::take(&mut self.statements)
                .into_iter()
                .partition(|statement| known.may_sign(statement));
            self.statements = kept;
            self.waiting
                .extend(without_a_signer.into_iter().map(|statement| Waiting {
                    statement,
                    signature_holds: true,
                }));
        }
        self.of_unknown_kinds
            .sort_by_key(|statement| (!holds_a_device_up(statement), statement.place_in_time()));
        let room = MOST_STATEMENTS.saturating_sub(self.count_of_statements());
        self.of_unknown_kinds.truncate(room.max(1));
        let room = room.saturating_sub(self.of_unknown_kinds.len());
        let too_many = self.waiting.len().saturating_sub(room);
        self.waiting.drain(..too_many);
    }

    fn drop_what_was_signed_last(&mut self) -> bool {
        let count_before = self.statements.len();
        let (mut removals, mut others): (Vec<_>, Vec<_>) = std::mem::take(&mut self.statements)
            .into_iter()
            .partition(removes_a_device);
        removals.sort_by_key(Statement::place_in_time);
        others.sort_by_key(Statement::place_in_time);
        removals.truncate(MOST_STATEMENTS - THE_FOUNDING);
        others.truncate(
            (MOST_STATEMENTS - THE_FOUNDING - removals.len())
                .min(MOST_STATEMENTS_THAT_REMOVE_NOTHING),
        );
        others.append(&mut removals);
        self.statements = others;
        self.statements.len() < count_before
    }
}

fn look_at(one: &Waiting, known: &Reached, keys: Option<&Keys>) -> Look {
    let Some(keys) = keys else {
        return Look::Waits {
            signature_holds: one.signature_holds,
        };
    };
    if !one.signature_holds && !one.statement.is_signed_by(keys.approval()) {
        Look::Drops
    } else if known.may_sign(&one.statement) {
        Look::Takes
    } else if known.may_sign_later(&one.statement) {
        Look::Waits {
            signature_holds: true,
        }
    } else {
        Look::Drops
    }
}

pub fn removes_a_device(statement: &Statement) -> bool {
    match statement.body() {
        Body::Remove(_) => true,
        Body::Found(_)
        | Body::Approve(_)
        | Body::MakeAdministrator(_)
        | Body::Renew(_)
        | Body::Unknown(_) => false,
    }
}

fn holds_a_device_up(statement: &Statement) -> bool {
    match statement.body() {
        Body::Unknown(unknown) => !unknown.may_go_on_without_it,
        Body::Found(_)
        | Body::Approve(_)
        | Body::MakeAdministrator(_)
        | Body::Renew(_)
        | Body::Remove(_) => false,
    }
}

fn numbered(name: &str, number: usize) -> String {
    if number > 1 {
        format!("{} ({number})", shown(name))
    } else {
        shown(name)
    }
}
