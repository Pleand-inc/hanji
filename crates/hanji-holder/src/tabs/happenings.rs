use std::time::Instant;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::End;
use hanji_protocol::viewer::Secret;

use super::reaction::{Act, Asker, Reaction, Saving};
use super::starts::StartFailure;
use super::table::Tabs;
use super::terminal::Life;
use crate::programs;
use crate::programs::Happened;

const END_OF_A_PROGRAM_THAT_THE_PERSON_LEFT: End = End::Status(0);

fn end_told_by(end: programs::End) -> End {
    match end {
        programs::End::Status(status) => End::Status(status),
        programs::End::Signal(signal) => End::Signal(signal),
    }
}

impl Tabs {
    pub fn begun(&mut self, terminal: TerminalNumber, agent_secret: Option<String>) {
        if let Some(tab) = self
            .all_with_the_openings()
            .find(|tab| tab.has_the_agent(terminal))
        {
            tab.agent.secret = agent_secret.map(Secret::new);
        }
    }

    #[must_use]
    pub fn happened(&mut self, happened: &Happened, now: Instant) -> Reaction {
        match happened {
            Happened::Runs { terminal, .. } => self.runs(TerminalNumber(terminal.0), now),
            Happened::NotStarted { terminal, reason } => {
                self.start_failed(TerminalNumber(terminal.0), (*reason).into())
            }
            Happened::Printed { .. } => Reaction::default(),
            Happened::Ended { terminal, end } => {
                self.ended(TerminalNumber(terminal.0), (end_told_by(*end), now))
            }
        }
    }

    fn runs(&mut self, terminal: TerminalNumber, now: Instant) -> Reaction {
        if let Some(place) = self
            .openings
            .iter()
            .position(|tab| tab.has_the_agent(terminal))
        {
            let mut tab = self.openings.remove(place);
            let askers = tab.agent_runs(now);
            let outcome = Outcome::AcceptedWithTab(tab.number);
            self.in_order.push(tab);
            return Reaction {
                list_changed: true,
                terminals_changed: vec![terminal],
                saving: Some(Saving::BeforeTheAnswers),
                ..Reaction::default()
            }
            .answering(&askers, &outcome);
        }
        if let Some(reaction) = self.quick_shell_runs(terminal, now) {
            return reaction;
        }
        let Some((askers, list_changed)) = self.starts_to_run(terminal, now) else {
            return Reaction::default();
        };
        Reaction {
            list_changed,
            terminals_changed: vec![terminal],
            saving: Some(Saving::BeforeTheAnswers),
            ..Reaction::default()
        }
        .answering(&askers, &Outcome::Accepted)
    }

    fn starts_to_run(
        &mut self,
        terminal: TerminalNumber,
        now: Instant,
    ) -> Option<(Vec<Asker>, bool)> {
        if let Some(tab) = self.tab_of_the_agent(terminal) {
            let before = tab.shown();
            let askers = tab.agent_runs(now);
            return Some((askers, tab.shown() != before));
        }
        let drawer = self.tab_of_the_drawer(terminal)?.drawer.as_mut()?;
        let was_shown = drawer.terminal.ran_before();
        Some((drawer.terminal.runs(now).askers, !was_shown))
    }

    #[must_use]
    pub fn start_failed(&mut self, terminal: TerminalNumber, failure: StartFailure) -> Reaction {
        if let Some(place) = self
            .openings
            .iter()
            .position(|tab| tab.has_the_agent(terminal))
        {
            let mut tab = self.openings.remove(place);
            let start = tab.agent.terminal.starting.take().unwrap_or_default();
            let refusal = failure.refusal(&tab.plan.folder, &start);
            return Reaction::default().answering(&start.askers, &Outcome::Refused(refusal));
        }
        let Some((askers, refusal)) = self
            .quick_shell_did_not_start(terminal, failure)
            .or_else(|| self.goes_back_to_before_the_start(terminal, failure))
        else {
            return Reaction::default();
        };
        Reaction {
            terminals_changed: self
                .state_of(terminal)
                .map(|_| terminal)
                .into_iter()
                .collect(),
            ..Reaction::default()
        }
        .answering(&askers, &Outcome::Refused(refusal))
    }

    fn goes_back_to_before_the_start(
        &mut self,
        terminal: TerminalNumber,
        failure: StartFailure,
    ) -> Option<(Vec<Asker>, Refusal)> {
        if let Some(tab) = self.tab_of_the_agent(terminal) {
            let start = tab.agent.terminal.starting.take()?;
            let refusal = failure.refusal(&tab.plan.folder, &start);
            return Some((start.askers, refusal));
        }
        let tab = self.tab_of_the_drawer(terminal)?;
        let start = tab.drawer.as_mut()?.terminal.starting.take()?;
        tab.drawer.take_if(|drawer| !drawer.terminal.ran_before());
        let refusal = failure.refusal(&tab.plan.folder, &start);
        Some((start.askers, refusal))
    }

    fn ended(&mut self, terminal: TerminalNumber, step: (End, Instant)) -> Reaction {
        let (end, now) = step;
        let holder_is_ending = self.holder_is_ending;
        if let Some(tab) = self.tab_of_the_agent(terminal) {
            tab.agent.terminal.life = Life::Ended(end);
            let is_left_by_the_person =
                end == END_OF_A_PROGRAM_THAT_THE_PERSON_LEFT && !holder_is_ending;
            let loses_its_session = is_left_by_the_person && tab.session.is_some();
            if is_left_by_the_person {
                tab.is_left_by_the_person(now);
            }
            return Reaction {
                terminals_changed: vec![terminal],
                saving: loses_its_session.then_some(Saving::WithinASecond),
                ..Reaction::default()
            };
        }
        if let Some(reaction) = self.quick_shell_ended(terminal, end) {
            return reaction;
        }
        let Some(tab) = self.tab_of_the_drawer(terminal) else {
            return Reaction::default();
        };
        tab.drawer_ended(end, now);
        if tab.drawer.is_some() {
            return Reaction {
                terminals_changed: vec![terminal],
                ..Reaction::default()
            };
        }
        Reaction {
            acts: vec![Act::Close(terminal)],
            list_changed: true,
            ..Reaction::default()
        }
    }
}
