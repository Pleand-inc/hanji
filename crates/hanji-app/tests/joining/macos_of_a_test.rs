#![cfg(test)]

use hanji_configuration::pipe::order::{Notification, Order};
use hanji_configuration::pipe::told::Allowed;

#[derive(Debug)]
pub struct MacosOfATest {
    pub allows: Allowed,
    pub count_of_the_requests: usize,
    pub notifications: Vec<Notification>,
    pub mark: u32,
}

impl MacosOfATest {
    pub const fn that_allows_everything() -> Self {
        Self {
            allows: Allowed::NotificationsAndMarks,
            count_of_the_requests: 0,
            notifications: Vec::new(),
            mark: 0,
        }
    }

    pub fn take(&mut self, order: &Order) -> Option<Allowed> {
        if let Order::GiveTheNotification(given) = order {
            self.take_away(given.number);
            self.notifications.push(given.clone());
        }
        if let Order::TakeAwayTheNotification { number } = order {
            self.take_away(*number);
        }
        if let Order::MarkTheIcon(mark) = order {
            self.mark = *mark;
        }
        if *order == Order::AskForThePermission {
            self.count_of_the_requests += 1;
        }
        (*order == Order::AskWhatMacosAllows).then_some(self.allows)
    }

    fn take_away(&mut self, number: u32) {
        self.notifications.retain(|held| held.number != number);
    }

    pub fn take_everything_away(&mut self) {
        self.notifications.clear();
        self.mark = 0;
    }

    pub fn texts(&self) -> Vec<(&str, &str)> {
        self.notifications
            .iter()
            .map(|held| (held.title.as_str(), held.text.as_str()))
            .collect()
    }
}
