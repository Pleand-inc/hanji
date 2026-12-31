use std::path::Path;
use std::time::Instant;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::StatusRecord;
use hanji_protocol::viewer::{Looking, Secret, Session, Tell};

use super::names::name_from_a_title;
use super::reaction::{Asker, ConnectionNumber, Reaction, Saving, Sent};
use super::sessions::is_a_session;
use super::statuses::final_report_in;
use super::tab::Tab;
use super::table::Tabs;
use hanji_protocol::deciding_record::record_that_decides;

impl Tabs {
    #[must_use]
    pub fn title_is(&mut self, terminal: TerminalNumber, title: &str) -> Reaction {
        let Some(tab) = self
            .all_with_the_openings()
            .find(|tab| tab.has_the_agent(terminal) && tab.agent.title != title)
        else {
            return Reaction::default();
        };
        title.clone_into(&mut tab.agent.title);
        let name = name_from_a_title(title);
        if !tab.agent.terminal.is_running() || tab.name_of_its_title == name {
            return Reaction::default();
        }
        let name_before = tab.name();
        tab.name_of_its_title = name;
        Reaction {
            list_changed: tab.name() != name_before,
            saving: Some(Saving::WithinASecond),
            ..Reaction::default()
        }
    }

    #[must_use]
    pub fn records_are(
        &mut self,
        told: (TerminalNumber, &[StatusRecord]),
        now: Instant,
    ) -> Reaction {
        let (terminal, records) = told;
        let Some(tab) = self
            .in_order
            .iter_mut()
            .find(|tab| tab.has_the_agent(terminal))
            .filter(|tab| tab.agent.terminal.starting.is_none() && tab.agent.terminal.ran_before())
        else {
            return Reaction::default();
        };
        let before = tab.shown();
        tab.agent.status = record_that_decides(records).map(|record| record.status);
        tab.agent.final_report = final_report_in(records, tab.agent.final_report.take(), now);
        if let Some(report) = &mut tab.agent.final_report {
            report.is_seen_through(self.looks.viewers_that_look_at(tab.number, now));
        }
        Reaction {
            list_changed: tab.shown() != before,
            ..Reaction::default()
        }
    }

    #[must_use]
    pub fn session_is(&mut self, sent: Sent<Session>, home: &Path) -> Reaction {
        let Session {
            request,
            secret,
            session,
            prompt,
        } = sent.message;
        let asker = Asker {
            by: sent.by,
            request,
        };
        let number = self
            .tab_whose_agent_has(&secret)
            .map(|tab| tab.agent.terminal.number)
            .filter(|_| is_a_session(&session));
        let Some(number) = number else {
            return Reaction::refusing(asker, Refusal::SessionRefused);
        };
        let mut changed = false;
        for tab in self.all_with_the_openings() {
            changed |= match (tab.has_the_agent(number), &prompt) {
                (true, Some(_)) => tab.takes_the_session(&session),
                (true, None) => tab.begins_the_session(&session),
                (false, _) => tab.loses_the_session(&session),
            };
        }
        let session_and_home = (session.as_str(), home);
        let mut reaction = prompt
            .zip(self.tab_whose_agent_has(&secret))
            .map_or_default(|(prompt, tab)| {
                tab.changes_its_texts(|texts| texts.are_given_by(&prompt, session_and_home))
            });
        if changed {
            reaction.saving = Some(Saving::WithinASecond);
        }
        reaction.answering(&[asker], &Outcome::Accepted)
    }

    #[must_use]
    pub fn texts_are_told(&mut self, sent: Sent<Tell>) -> Reaction {
        let Tell {
            request,
            secret,
            asked,
            place,
        } = sent.message;
        let asker = Asker {
            by: sent.by,
            request,
        };
        match self.tab_whose_agent_has(&secret) {
            Some(tab) => tab
                .changes_its_texts(|texts| texts.are_told(asked.as_deref(), place.as_deref()))
                .answering(&[asker], &Outcome::Accepted),
            None => Reaction::refusing(asker, Refusal::TellRefused),
        }
    }

    fn tab_whose_agent_has(&mut self, secret: &Secret) -> Option<&mut Tab> {
        self.all_with_the_openings()
            .find(|tab| tab.agent.secret.as_ref() == Some(secret))
    }

    #[must_use]
    pub fn looking(&mut self, sent: Sent<Looking>, now: Instant) -> Reaction {
        let reaction = self.time_passed(now);
        self.looks.change(sent, now);
        reaction
    }

    #[must_use]
    pub fn viewer_left(&mut self, viewer: ConnectionNumber, now: Instant) -> Reaction {
        let reaction = self.time_passed(now);
        self.looks.end(viewer);
        reaction
    }

    #[must_use]
    pub fn viewer_was_cut_off(
        &mut self,
        viewer: ConnectionNumber,
        moments: (Instant, Instant),
    ) -> Reaction {
        let (last_frame_of_its_device, now) = moments;
        let mut reaction = self.viewer_left(viewer, now);
        for tab in &mut self.in_order {
            if let Some(report) = &mut tab.agent.final_report {
                let was_seen = report.was_seen();
                report.was_not_seen_through(viewer, last_frame_of_its_device);
                reaction.list_changed |= report.was_seen() != was_seen;
            }
        }
        reaction
    }

    #[must_use]
    pub fn time_passed(&mut self, now: Instant) -> Reaction {
        let mut list_changed = false;
        for tab in &mut self.in_order {
            if let Some(report) = &mut tab.agent.final_report {
                let was_seen = report.was_seen();
                report.is_seen_through(self.looks.viewers_that_look_at(tab.number, now));
                list_changed |= report.was_seen() != was_seen;
            }
        }
        Reaction {
            list_changed,
            ..Reaction::default()
        }
    }

    #[must_use]
    pub fn wakes_at(&self) -> Option<Instant> {
        self.in_order
            .iter()
            .filter(|tab| {
                tab.agent
                    .final_report
                    .as_ref()
                    .is_some_and(|report| !report.was_seen())
            })
            .filter_map(|tab| self.looks.first_moment_at_which_is_looked_at(tab.number))
            .min()
    }
}
