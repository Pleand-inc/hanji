use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use hanji_protocol::relay::RelayHost;
use hanji_system::{Awaited, Source};
use serde::{Deserialize, Serialize};

use crate::log::Log;
use crate::records::content::{Content, Kept, Save, Standing};
use crate::records::disk::Disk;
use crate::records::failure::Failure;
use crate::records::form::Records;
use crate::records::keeper::{ChangeNumber, Fate, Keeper, Step};
use crate::records::shelf::{Damage, Found, Shelf};
use crate::records::writer::{Job, Writer};

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Opening {
    pub records: Records,
    pub trust: Vec<u8>,
    pub tabs_stand: Standing,
    pub trust_stands: Standing,
    pub set_aside: Option<String>,
}

impl Opening {
    #[must_use]
    pub fn of_what_was_found(found: Found, trust: Vec<u8>) -> Self {
        Self {
            records: found.records,
            trust,
            tabs_stand: found
                .damage
                .as_ref()
                .map_or(Standing::Saved, Damage::standing),
            trust_stands: Standing::Saved,
            set_aside: found.damage.and_then(|damage| damage.set_aside.ok()),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum News {
    Settled {
        kept: Kept,
        number: ChangeNumber,
        fate: Fate,
    },
    Stands {
        kept: Kept,
        standing: Standing,
    },
    SetAside(String),
}

#[derive(Debug)]
pub struct Keeping {
    tabs: Keeper,
    trust: Keeper,
    relay: Keeper,
    set_aside: Option<String>,
    writer: Writer,
}

impl Keeping {
    pub fn start<D: Disk + Send + 'static>(
        mut shelf: Shelf<D>,
        log: &Path,
        opening: Opening,
    ) -> io::Result<Self> {
        let now = Instant::now();
        let (relay, relay_stands) = shelf.read_relay();
        Ok(Self {
            tabs: Keeper::new(Content::Tabs(opening.records), opening.tabs_stand, now),
            trust: Keeper::new(Content::Trust(opening.trust), opening.trust_stands, now),
            relay: Keeper::new(Content::Relay(relay), relay_stands, now),
            set_aside: opening.set_aside,
            writer: Writer::start(shelf, log)?,
        })
    }

    #[must_use]
    pub fn log(&self) -> Log {
        self.writer.log()
    }

    #[must_use]
    pub fn standing_of(&self, kept: Kept) -> Standing {
        match kept {
            Kept::Tabs => self.tabs.standing(),
            Kept::Trust => self.trust.standing(),
            Kept::Relay => self.relay.standing(),
        }
    }

    #[must_use]
    pub fn relay(&self) -> Option<&RelayHost> {
        self.relay.in_force().relay()
    }

    #[must_use]
    pub fn set_aside(&self) -> Option<&str> {
        self.set_aside.as_deref()
    }

    pub fn change_tabs(&mut self, records: Records, now: Instant) {
        self.tabs.change(Content::Tabs(records), now);
    }

    pub fn change_tabs_before_an_answer(&mut self, records: Records, now: Instant) -> ChangeNumber {
        self.tabs
            .change_before_an_answer(Content::Tabs(records), now)
    }

    pub fn take_trust_away(&mut self, trust: Vec<u8>, now: Instant) -> ChangeNumber {
        self.trust
            .change_before_an_answer(Content::Trust(trust), now)
    }

    pub fn offer_trust(&mut self, trust: Vec<u8>, now: Instant) -> ChangeNumber {
        self.trust.offer(Content::Trust(trust), now)
    }

    pub fn change_relay(&mut self, relay: Option<RelayHost>, now: Instant) -> ChangeNumber {
        self.relay
            .change_before_an_answer(Content::Relay(relay), now)
    }

    pub fn turn(&mut self, now: Instant) -> io::Result<Vec<News>> {
        let mut news = Vec::new();
        for outcome in self.writer.outcomes()? {
            if let (Kept::Tabs, Some(name)) = (outcome.kept, outcome.set_aside) {
                self.set_aside = Some(name.clone());
                news.push(News::SetAside(name));
            }
            self.keeper_of(outcome.kept).take(&outcome.result, now);
        }
        for kept in [Kept::Tabs, Kept::Trust, Kept::Relay] {
            news.extend(self.turn_of(kept, now));
        }
        Ok(news)
    }

    #[must_use]
    pub fn wakes_at(&self) -> Option<Instant> {
        self.keepers()
            .into_iter()
            .filter_map(Keeper::wakes_at)
            .min()
    }

    #[must_use]
    pub fn waits_for_the_disk(&self) -> bool {
        self.keepers().into_iter().any(Keeper::waits_for_the_disk)
    }

    fn keepers(&self) -> [&Keeper; 3] {
        [&self.tabs, &self.trust, &self.relay]
    }

    #[must_use]
    pub fn as_an_opening(&self) -> Opening {
        let trust_is_unsaved = self.trust.waits_for_the_disk() || self.trust.unsent().is_some();
        Opening {
            records: self.tabs.in_force().tabs(),
            trust: self.trust.in_force().trust(),
            tabs_stand: self.tabs.standing(),
            trust_stands: if trust_is_unsaved {
                Standing::NotSaved
            } else {
                self.trust.standing()
            },
            set_aside: self.set_aside.clone(),
        }
    }

    pub fn does_all_that_was_given(&self, within: Duration) -> Result<(), Failure> {
        self.writer.does_all_that_was_given(within)
    }

    pub fn end(self, within: Duration) -> Result<(), Failure> {
        for save in self.keepers().into_iter().filter_map(Keeper::unsent) {
            self.writer.give(Job::Save(save))?;
        }
        self.writer.end(within)
    }

    fn turn_of(&mut self, kept: Kept, now: Instant) -> Vec<News> {
        let mut news = Vec::new();
        loop {
            let steps = self.keeper_of(kept).turn(now);
            if steps.is_empty() {
                return news;
            }
            for step in steps {
                match step {
                    Step::Settled(number, fate) => news.push(News::Settled { kept, number, fate }),
                    Step::Stands(standing) => news.push(News::Stands { kept, standing }),
                    Step::Save(save) => self.hand_over(save, now),
                }
            }
        }
    }

    fn hand_over(&mut self, save: Save, now: Instant) {
        let kept = save.content.kept();
        if let Err(failure) = self.writer.give(Job::Save(save)) {
            self.keeper_of(kept).take(&Err(failure), now);
        }
    }

    fn keeper_of(&mut self, kept: Kept) -> &mut Keeper {
        match kept {
            Kept::Tabs => &mut self.tabs,
            Kept::Trust => &mut self.trust,
            Kept::Relay => &mut self.relay,
        }
    }
}

impl Awaited for Keeping {
    fn source(&self) -> Source {
        self.writer.source()
    }
}
