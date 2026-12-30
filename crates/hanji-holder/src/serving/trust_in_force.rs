use std::collections::BTreeSet;

use hanji_trust::{DeviceId, GroupId, GroupKind, Record, Statement, StatementId, Trust};

use super::apps::Topic;
use super::engine::Engine;
use super::holder::Holder;
use crate::trusting::{Change, changes_between, removals_in};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    ThisComputer,
    TheRelay,
    AMember(DeviceId),
    OurApp(DeviceId),
    TheEndOfAPlace,
}

impl Source {
    pub const fn words(self) -> &'static str {
        match self {
            Self::ThisComputer => "an act at this computer",
            Self::TheRelay => "the relay brought it",
            Self::AMember(_) => "a member brought it over its channel",
            Self::OurApp(_) => "the app brought it from another computer",
            Self::TheEndOfAPlace => "the place in the organization ended",
        }
    }
}

fn identities_held_by(trust: &Trust, group: GroupId) -> BTreeSet<StatementId> {
    trust
        .record_of(group)
        .map_or_default(Record::to_give)
        .iter()
        .map(Statement::identity)
        .collect()
}

fn new_ones_of(statements: Vec<Statement>, trust: &Trust) -> Vec<Statement> {
    let held = [GroupKind::Personal, GroupKind::Organization]
        .into_iter()
        .filter_map(|kind| trust.record(kind))
        .flat_map(|record| identities_held_by(trust, record.group()))
        .collect::<BTreeSet<_>>();
    statements
        .into_iter()
        .filter(|statement| {
            trust.record_of(statement.group()).is_some() && !held.contains(&statement.identity())
        })
        .collect()
}

impl<E: Engine> Holder<E> {
    pub(super) fn trust_becomes(&mut self, next: Trust, source: Source) -> bool {
        let Some(before) = self.acts.trust.replace(next) else {
            return false;
        };
        let changes = self
            .acts
            .trust
            .as_ref()
            .map_or_default(|after| changes_between(&before, after));
        if changes.is_empty() {
            return false;
        }
        self.removals_follow(&changes);
        self.log_the_changes(&changes, source);
        self.tell_the_changes(&changes);
        self.pass_on(&changes, source);
        self.is_open_to_other_devices(self.is_open_by_its_list());
        self.channels.has_to_look();
        self.judge_the_channels();
        true
    }

    fn removals_follow(&mut self, changes: &[Change]) {
        let Some(trust) = &self.acts.trust else {
            return;
        };
        self.acts.removals.follow(trust);
        for change in changes {
            match change {
                Change::Joined { kind } => {
                    if let Some(record) = trust.record(*kind) {
                        self.acts
                            .removals
                            .came_with_the_record_of(record, self.keeping.relay());
                    }
                }
                Change::Took(_)
                | Change::LetIn(_)
                | Change::TakenOff(_)
                | Change::Opened
                | Change::Closed => {}
            }
        }
    }

    fn kind_of(&self, group: GroupId) -> Option<GroupKind> {
        self.acts
            .trust
            .as_ref()
            .and_then(|trust| trust.record_of(group))
            .map(Record::kind)
    }

    fn tell_the_changes(&mut self, changes: &[Change]) {
        for change in changes {
            match change {
                Change::Joined { kind } => self.acts.tell(Topic::record_of(*kind)),
                Change::Took(statement) => {
                    if let Some(kind) = self.kind_of(statement.group()) {
                        self.acts.tell(Topic::record_of(kind));
                    }
                    self.acts.tell(Topic::Removals);
                }
                Change::LetIn(_) | Change::TakenOff(_) => self.acts.tell(Topic::LetIn),
                Change::Opened | Change::Closed => self.acts.tell(Topic::IsOpen),
            }
        }
    }

    fn pass_on(&mut self, changes: &[Change], source: Source) {
        let taken = changes
            .iter()
            .filter_map(|change| match change {
                Change::Took(statement) => Some(statement.as_ref().clone()),
                Change::Joined { .. }
                | Change::LetIn(_)
                | Change::TakenOff(_)
                | Change::Opened
                | Change::Closed => None,
            })
            .collect::<Vec<_>>();
        if source != Source::TheRelay {
            self.channels.give_to_the_relays(&taken);
        }
        let Some(trust) = &self.acts.trust else {
            return;
        };
        self.channels.give_to_the_devices(&taken, (trust, source));
    }

    pub(super) fn take_statements(&mut self, statements: Vec<Statement>, source: Source) {
        let removals = removals_in(&statements)
            .map(|(statement, _)| statement.identity())
            .collect::<Vec<_>>();
        let Some(trust) = &self.acts.trust else {
            return;
        };
        let new = new_ones_of(statements, trust);
        let has_changed = if new.is_empty() {
            false
        } else {
            let mut next = trust.clone();
            next.take(new, self.acts.seconds());
            self.trust_becomes(next, source)
        };
        if self.note_who_has(&removals, source) {
            self.acts.tell(Topic::Removals);
            self.channels.has_to_look();
            self.write_the_trust_down();
        } else if has_changed {
            self.write_the_trust_down();
        }
    }

    fn note_who_has(&mut self, removals: &[StatementId], source: Source) -> bool {
        let known = &mut self.acts.removals;
        let mut has_changed = false;
        for removal in removals {
            has_changed |= match source {
                Source::TheRelay => known.the_relay_got(*removal, self.keeping.relay()),
                Source::AMember(member) | Source::OurApp(member) => {
                    known.a_member_told(member, *removal)
                }
                Source::ThisComputer | Source::TheEndOfAPlace => false,
            };
        }
        has_changed
    }

    pub(super) fn the_relay_stored(&mut self, removals: &[StatementId]) {
        if self.note_who_has(removals, Source::TheRelay) {
            self.acts.tell(Topic::Removals);
            self.channels.has_to_look();
            self.write_the_trust_down();
        }
    }

    pub(super) fn look_at_the_places(&mut self) {
        let now = self.acts.seconds();
        let Some(trust) = &self.acts.trust else {
            return;
        };
        let a_place_ended = trust.list().devices().into_iter().any(|device| {
            !trust
                .record(GroupKind::Organization)
                .is_some_and(|record| record.admits(device, now))
        });
        if a_place_ended {
            let mut next = trust.clone();
            next.end_entries_without_a_place(now);
            self.trust_becomes(next, Source::TheEndOfAPlace);
            self.write_the_trust_down();
        }
        self.judge_the_channels();
    }
}
