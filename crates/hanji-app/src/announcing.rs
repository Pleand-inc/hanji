use std::collections::BTreeMap;

use hanji_protocol::numbers::TabNumber;
use hanji_protocol::terminal::{BlockedBy, Status};

use crate::configuration::view::{Condition, ViewedTab};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BeginsToAsk {
    pub tab: TabNumber,
    pub name: String,
    pub place: String,
    pub asks_for: &'static str,
}

impl BeginsToAsk {
    #[must_use]
    pub fn sentence(&self) -> String {
        format!("{}: {}", self.name, self.asks_for)
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Announcing {
    asking: Option<BTreeMap<TabNumber, &'static str>>,
}

fn what_it_asks_for(held: &ViewedTab) -> Option<&'static str> {
    let status = held.status.as_ref().filter(|_| !held.is_seen())?;
    match (held.condition, status.status) {
        (Condition::Off, _)
        | (_, Status::Idle | Status::Working)
        | (Condition::Ended, Status::Blocked) => None,
        (Condition::Running, Status::Blocked) => Some(match status.kind {
            Some(BlockedBy::Permission) => "허락 필요",
            Some(BlockedBy::Question) => "답변 필요",
            Some(BlockedBy::Auth) => "로그인 필요",
            None => "확인 필요",
        }),
        (Condition::Running | Condition::Ended, Status::Error) => Some("오류"),
        (Condition::Running | Condition::Ended, Status::Done) => Some("완료"),
    }
}

impl Announcing {
    pub fn what_begins_in(&mut self, tabs: &[ViewedTab]) -> Vec<BeginsToAsk> {
        let asking: BTreeMap<TabNumber, &'static str> = tabs
            .iter()
            .filter_map(|held| Some((held.tab.number, what_it_asks_for(held)?)))
            .collect();
        let begun = match &self.asking {
            None => Vec::new(),
            Some(before) => tabs
                .iter()
                .filter_map(|held| {
                    let tab = held.tab.number;
                    let asks_for = asking.get(&tab)?;
                    let is_new = before.get(&tab) != Some(asks_for);
                    is_new.then(|| BeginsToAsk {
                        tab,
                        name: held.tab.name.clone(),
                        place: held.tab.place.clone(),
                        asks_for,
                    })
                })
                .collect(),
        };
        self.asking = Some(asking);
        begun
    }

    #[must_use]
    pub fn asks(&self, tab: TabNumber) -> bool {
        self.asking
            .as_ref()
            .is_some_and(|asking| asking.contains_key(&tab))
    }
}
