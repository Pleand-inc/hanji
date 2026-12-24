use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use hanji_protocol::numbers::TabNumber;
use hanji_protocol::viewer::Looking;

use super::reaction::{ConnectionNumber, Sent};

const UNTIL_A_TAB_IS_LOOKED_AT: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Look {
    tab: TabNumber,
    counts_from: Instant,
}

#[derive(Debug, Default)]
pub struct Looks {
    of_each_viewer: BTreeMap<ConnectionNumber, Look>,
}

impl Looks {
    pub fn change(&mut self, sent: Sent<Looking>, now: Instant) {
        let shown = sent.message.tab.filter(|_| sent.message.is_in_front);
        if self.of_each_viewer.get(&sent.by).map(|look| look.tab) == shown {
            return;
        }
        match shown {
            None => self.end(sent.by),
            Some(tab) => {
                let look = Look {
                    tab,
                    counts_from: now + UNTIL_A_TAB_IS_LOOKED_AT,
                };
                self.of_each_viewer.insert(sent.by, look);
            }
        }
    }

    pub fn end(&mut self, viewer: ConnectionNumber) {
        self.of_each_viewer.remove(&viewer);
    }

    pub fn first_moment_at_which_is_looked_at(&self, tab: TabNumber) -> Option<Instant> {
        self.of_each_viewer
            .values()
            .filter(|look| look.tab == tab)
            .map(|look| look.counts_from)
            .min()
    }

    pub fn viewers_that_look_at(
        &self,
        tab: TabNumber,
        now: Instant,
    ) -> impl Iterator<Item = ConnectionNumber> {
        self.of_each_viewer
            .iter()
            .filter(move |(_, look)| look.tab == tab && now >= look.counts_from)
            .map(|(viewer, _)| *viewer)
    }
}
