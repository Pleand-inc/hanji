use std::collections::BTreeSet;

use hanji_trust::{DeviceId, GroupKind, List, Record, Statement, Trust};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Change {
    Joined { kind: GroupKind },
    Took(Box<Statement>),
    LetIn(DeviceId),
    TakenOff(DeviceId),
    Opened,
    Closed,
}

fn statements_new_in(after: &Record, before: Option<&Record>) -> Vec<Statement> {
    let held = before
        .map_or_default(Record::to_give)
        .iter()
        .map(Statement::identity)
        .collect::<BTreeSet<_>>();
    after
        .to_give()
        .into_iter()
        .filter(|statement| !held.contains(&statement.identity()))
        .collect()
}

fn changes_of_a_record(after: &Record, (before, own): (Option<&Record>, DeviceId)) -> Vec<Change> {
    let was_joined = before.is_none() && after.founding().founder.identity() != own;
    was_joined
        .then_some(Change::Joined { kind: after.kind() })
        .into_iter()
        .chain(
            statements_new_in(after, before)
                .into_iter()
                .map(Box::new)
                .map(Change::Took),
        )
        .collect()
}

fn changes_of_the_list(before: &List, after: &List) -> Vec<Change> {
    let let_in = after
        .devices()
        .into_iter()
        .filter(|device| !before.holds(*device))
        .map(Change::LetIn);
    let taken_off = before
        .devices()
        .into_iter()
        .filter(|device| !after.holds(*device))
        .map(Change::TakenOff);
    let turned = match (before.is_open_to_others(), after.is_open_to_others()) {
        (false, true) => Some(Change::Opened),
        (true, false) => Some(Change::Closed),
        (true, true) | (false, false) => None,
    };
    let_in.chain(taken_off).chain(turned).collect()
}

#[must_use]
pub fn changes_between(before: &Trust, after: &Trust) -> Vec<Change> {
    let own = after.own_identity();
    [GroupKind::Personal, GroupKind::Organisation]
        .into_iter()
        .filter_map(|kind| {
            let after = after.record(kind)?;
            Some(changes_of_a_record(after, (before.record(kind), own)))
        })
        .flatten()
        .chain(changes_of_the_list(before.list(), after.list()))
        .collect()
}
