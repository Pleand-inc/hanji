use std::time::Instant;

use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::Command;

use super::commands::Plan;
use super::numbers::Numbers;
use super::reaction::{Reaction, Saving};
use super::tab::Tab;
use super::table::Tabs;
use crate::records;

fn kept(command: &Command) -> Vec<String> {
    [&command.program]
        .into_iter()
        .chain(&command.arguments)
        .cloned()
        .collect()
}

fn command_of(kept: Vec<String>) -> Command {
    let mut parts = kept.into_iter();
    Command {
        program: parts.next().unwrap_or_default(),
        arguments: parts.collect(),
    }
}

fn record_of(tab: &Tab) -> records::Tab {
    records::Tab {
        number: tab.number.0,
        given_name: tab.given_name.clone(),
        name_of_its_title: tab.name_of_its_title.clone(),
        folder: tab.plan.folder.clone(),
        start_command: kept(&tab.plan.start),
        resume_command: tab.plan.resume.as_ref().map(kept),
        session: tab.session.clone(),
        texts: tab.texts.clone(),
    }
}

impl Tabs {
    #[must_use]
    pub fn after_the_last_holder(records: records::Records) -> Self {
        let mut numbers = Numbers::after_the_tab(records.highest_tab_number);
        let in_order = records
            .tabs
            .into_iter()
            .map(|record| {
                let plan = Plan {
                    folder: record.folder,
                    start: command_of(record.start_command),
                    resume: record.resume_command.map(command_of),
                };
                Tab {
                    given_name: record.given_name,
                    name_of_its_title: record.name_of_its_title,
                    session: record.session,
                    texts: record.texts,
                    ..Tab::new(TabNumber(record.number), numbers.next_terminal(), plan)
                }
            })
            .collect();
        Self {
            in_order,
            numbers,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn records(&self, programs: Vec<records::Program>) -> records::Records {
        records::Records {
            highest_tab_number: self.numbers.highest_of_a_tab,
            tabs: self.in_order.iter().map(record_of).collect(),
            programs,
        }
    }

    #[must_use]
    pub fn holder_is_told_to_end(&mut self, now: Instant) -> Reaction {
        self.holder_is_ending = true;
        let mut changed = false;
        for tab in &mut self.in_order {
            changed |= tab.counts_as_running_when_it_was_left_shortly_before(now);
        }
        Reaction {
            saving: changed.then_some(Saving::WithinASecond),
            ..Reaction::default()
        }
    }
}
