use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use hanji_configuration::pipe::order::{Notification, Order};
use hanji_configuration::pipe::told::Allowed;
use hanji_configuration::runtime::Notifications;
use hanji_protocol::numbers::TabNumber;

use crate::announcing::BeginsToAsk;

const TIME_UNTIL_A_SHOWN_TAB_IS_LOOKED_AT: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Look {
    tab: TabNumber,
    counts_from: Instant,
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Call {
    notification: Notification,
    waits_for_macos: bool,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Attention {
    look: Option<Look>,
    calls: BTreeMap<TabNumber, Call>,
    numbers: BTreeMap<TabNumber, u32>,
    last_number: u32,
    mark: u32,
    has_asked_the_person: bool,
    has_changed: bool,
    is_refused: bool,
    orders: Vec<Order>,
}

impl Attention {
    pub fn look_at(&mut self, shown: Option<TabNumber>, now: Instant) {
        self.look = shown.map(|tab| {
            let before = self.look.filter(|look| look.tab == tab);
            before.unwrap_or(Look {
                tab,
                counts_from: now + TIME_UNTIL_A_SHOWN_TAB_IS_LOOKED_AT,
            })
        });
        if let Some(looked_at) = self.tab_looked_at(now) {
            self.end_the_calls_but(|tab| tab != looked_at);
        }
    }

    fn tab_looked_at(&self, now: Instant) -> Option<TabNumber> {
        self.look
            .filter(|look| look.counts_from <= now)
            .map(|look| look.tab)
    }

    pub fn call_for(&mut self, begun: BeginsToAsk, now: Instant) {
        if self.tab_looked_at(now) == Some(begun.tab) {
            return;
        }
        let notification = Notification {
            number: self.number_of(begun.tab),
            title: begun.name,
            subtitle: begun.place,
            text: begun.asks_for.words.to_owned(),
        };
        let call = Call {
            notification,
            waits_for_macos: true,
        };
        self.calls.insert(begun.tab, call);
        self.has_changed = true;
    }

    fn number_of(&mut self, tab: TabNumber) -> u32 {
        *self.numbers.entry(tab).or_insert_with(|| {
            self.last_number = self.last_number.wrapping_add(1);
            self.last_number
        })
    }

    #[must_use]
    pub fn tab_of(&self, number: u32) -> Option<TabNumber> {
        let mut numbers = self.numbers.iter();
        numbers
            .find(|(_, held)| **held == number)
            .map(|(tab, _)| *tab)
    }

    pub fn end_the_calls_but(&mut self, goes_on: impl Fn(TabNumber) -> bool) {
        for (_, call) in self.calls.extract_if(.., |tab, _| !goes_on(*tab)) {
            let number = call.notification.number;
            self.orders.push(Order::TakeAwayTheNotification { number });
            self.has_changed = true;
        }
    }

    pub fn end_every_call(&mut self) {
        self.end_the_calls_but(|_| false);
    }

    pub fn begin_with_other_tabs(&mut self) {
        self.end_every_call();
        self.numbers.clear();
        self.look = None;
    }

    #[must_use]
    pub fn notifications(&self) -> Notifications {
        if self.is_refused {
            Notifications::AreRefused
        } else {
            Notifications::AreAllowed
        }
    }

    pub fn take_what_macos_allows(&mut self, allowed: Allowed) {
        self.is_refused = allowed == Allowed::Nothing;
        match allowed {
            Allowed::NotDecided => {
                if !self.calls.is_empty() && !self.has_asked_the_person {
                    self.has_asked_the_person = true;
                    self.orders.push(Order::AskForThePermission);
                }
            }
            Allowed::Nothing => {
                for call in self.calls.values_mut() {
                    call.waits_for_macos = false;
                }
            }
            Allowed::Notifications | Allowed::NotificationsAndMarks => self.give_what_waits(),
        }
        self.mark_the_icon(allowed == Allowed::NotificationsAndMarks);
    }

    fn give_what_waits(&mut self) {
        for call in self.calls.values_mut() {
            if std::mem::take(&mut call.waits_for_macos) {
                let notification = call.notification.clone();
                self.orders.push(Order::GiveTheNotification(notification));
            }
        }
    }

    fn mark_the_icon(&mut self, is_allowed: bool) {
        let count = u32::try_from(self.calls.len()).unwrap_or(u32::MAX);
        let mark = if is_allowed { count } else { 0 };
        if self.mark != mark {
            self.mark = mark;
            self.orders.push(Order::MarkTheIcon(mark));
        }
    }

    pub fn orders_due(&mut self) -> Vec<Order> {
        if std::mem::take(&mut self.has_changed) {
            self.orders.push(Order::AskWhatMacosAllows);
        }
        std::mem::take(&mut self.orders)
    }

    #[must_use]
    pub fn next_change(&self) -> Option<Instant> {
        self.look
            .filter(|look| self.calls.contains_key(&look.tab))
            .map(|look| look.counts_from)
    }
}
