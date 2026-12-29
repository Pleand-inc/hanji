use std::mem;

use hanji_protocol::answer::Records;

use super::engine::Engine;
use super::failure::Failure;
use super::holder::Holder;
use crate::records::{ChangeNumber, Kept, News, Standing};
use crate::tabs::Answered;

#[derive(Debug)]
struct Held {
    answers: Vec<Answered>,
    change: Option<ChangeNumber>,
}

#[derive(Debug, Default)]
pub struct Saves {
    held: Vec<Held>,
    is_unsaved: bool,
}

impl Saves {
    pub fn hold(&mut self, answers: Vec<Answered>) {
        self.held.push(Held {
            answers,
            change: None,
        });
    }

    pub fn something_changed(&mut self) {
        self.is_unsaved = true;
    }

    #[cfg(unix)]
    pub fn holds_no_answer(&self) -> bool {
        self.held.is_empty()
    }

    fn holds_what_is_not_given_to_the_disk(&self) -> bool {
        self.held.iter().any(|held| held.change.is_none())
    }

    fn are_given_to_the_disk_with(&mut self, change: ChangeNumber) {
        for held in &mut self.held {
            held.change.get_or_insert(change);
        }
    }

    fn settled_up_to(&mut self, change: ChangeNumber) -> Vec<Answered> {
        self.held
            .extract_if(.., |held| held.change.is_some_and(|own| own <= change))
            .flat_map(|held| held.answers)
            .collect()
    }
}

impl<E: Engine> Holder<E> {
    pub(super) fn save(&mut self) -> Result<(), Failure> {
        self.give_what_changed_to_the_disk();
        for news in self.keeping.turn(self.now).map_err(Failure::DiskNotHeard)? {
            self.take_news_of_the_disk(&news);
        }
        Ok(())
    }

    pub(super) fn give_what_changed_to_the_disk(&mut self) {
        let answers_wait = self.saves.holds_what_is_not_given_to_the_disk();
        if answers_wait && !self.processes.a_program_has_no_known_start() {
            let records = self.tabs.records(self.processes.records());
            let change = self.keeping.change_tabs_before_an_answer(records, self.now);
            self.saves.are_given_to_the_disk_with(change);
            self.saves.is_unsaved = false;
        } else if mem::take(&mut self.saves.is_unsaved) {
            let records = self.tabs.records(self.processes.records());
            self.keeping.change_tabs(records, self.now);
        }
    }

    fn take_news_of_the_disk(&mut self, news: &News) {
        match news {
            News::Settled {
                kept: Kept::Tabs,
                number,
                ..
            } => {
                for answered in self.saves.settled_up_to(*number) {
                    self.answer(
                        (answered.to, answered.answer.request),
                        answered.answer.outcome,
                    );
                }
            }
            News::Stands {
                kept: Kept::Tabs, ..
            } => {
                for connection in self
                    .connections
                    .values_mut()
                    .filter(|connection| connection.is_attached())
                {
                    connection.pending.standing_of_the_records = true;
                }
            }
            News::SetAside(_) => {
                for connection in self
                    .connections
                    .values_mut()
                    .filter(|connection| connection.is_attached())
                {
                    connection.pending.records_set_aside = true;
                }
            }
            News::Settled {
                kept: Kept::Trust,
                number,
                fate,
            } => self.trust_was_settled(*number, *fate),
            News::Stands {
                kept: Kept::Trust, ..
            } => self.trust_on_disk_stands_otherwise(),
            News::Settled {
                kept: Kept::Relay, ..
            }
            | News::Stands {
                kept: Kept::Relay, ..
            } => {}
        }
    }

    pub(super) fn standing_of_the_records(&self) -> Records {
        match self.keeping.standing_of(Kept::Tabs) {
            Standing::Saved => Records::Saved,
            Standing::NotSaved => Records::NotSaved,
        }
    }
}
