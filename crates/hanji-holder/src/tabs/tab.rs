use std::time::{Duration, Instant};

use hanji_protocol::answer::WouldStop;
use hanji_protocol::numbers::{Room, TabNumber, TerminalNumber};
use hanji_protocol::tabs;
use hanji_protocol::terminal::{End, Status};
use hanji_protocol::viewer::Secret;

use super::commands::{Plan, agent_wanted, shell_in};
use super::names::name_of_the_program;
use super::reaction::{Asker, Reaction, Saving};
use super::statuses::{FinalReport, is_work_that_closing_would_stop};
use super::terminal::{Life, Starting, Terminal};
use crate::programs::StartRequest;
use crate::records::Texts;

const LONGEST_FAILURE_AT_THE_START: Duration = Duration::from_secs(2);
const LONGEST_FROM_AN_END_TO_THAT_OF_THE_HOLDER: Duration = Duration::from_secs(5);

#[derive(Debug)]
pub struct Agent {
    pub terminal: Terminal,
    pub secret: Option<Secret>,
    pub title: String,
    pub status: Option<Status>,
    pub final_report: Option<FinalReport>,
    pub has_reported_its_session: bool,
    pub session_that_holds_nothing_yet: Option<String>,
}

#[derive(Debug)]
pub struct Drawer {
    pub terminal: Terminal,
    pub is_open: bool,
}

#[derive(Debug)]
pub struct LeftByThePerson {
    pub session: Option<String>,
    pub at: Instant,
}

#[derive(Debug)]
pub struct Tab {
    pub number: TabNumber,
    pub given_name: Option<String>,
    pub texts: Texts,
    pub name_of_its_title: Option<String>,
    pub plan: Plan,
    pub session: Option<String>,
    pub left_by_the_person: Option<LeftByThePerson>,
    pub agent: Agent,
    pub drawer: Option<Drawer>,
}

impl Agent {
    fn in_terminal(number: TerminalNumber) -> Self {
        Self {
            terminal: Terminal::new(number),
            secret: None,
            title: String::new(),
            status: None,
            final_report: None,
            has_reported_its_session: false,
            session_that_holds_nothing_yet: None,
        }
    }
}

impl Drawer {
    pub fn in_terminal(number: TerminalNumber) -> Self {
        Self {
            terminal: Terminal::new(number),
            is_open: false,
        }
    }

    fn failed_at_the_start(&self, end: End, now: Instant) -> bool {
        match self.terminal.life {
            Life::Running { since } => {
                end != End::Status(0)
                    && now.saturating_duration_since(since) <= LONGEST_FAILURE_AT_THE_START
            }
            Life::NotStarted | Life::Ended(_) => false,
        }
    }
}

fn what_would_stop(agent_works: bool, command_runs: bool) -> Option<WouldStop> {
    match (agent_works, command_runs) {
        (true, true) => Some(WouldStop::Both),
        (true, false) => Some(WouldStop::TheAgent),
        (false, true) => Some(WouldStop::TheCommandInTheDrawer),
        (false, false) => None,
    }
}

impl Tab {
    pub fn new(number: TabNumber, terminal: TerminalNumber, plan: Plan) -> Self {
        Self {
            number,
            given_name: None,
            texts: Texts::default(),
            name_of_its_title: None,
            plan,
            session: None,
            left_by_the_person: None,
            agent: Agent::in_terminal(terminal),
            drawer: None,
        }
    }

    pub fn name(&self) -> String {
        let asked = Some(self.texts.asked.in_force()).filter(|asked| !asked.is_empty());
        self.given_name
            .as_deref()
            .or(asked)
            .or(self.name_of_its_title.as_deref())
            .map_or_else(
                || name_of_the_program(&self.plan.start.program),
                str::to_owned,
            )
    }

    pub fn shown_drawer(&self) -> Option<&Drawer> {
        self.drawer
            .as_ref()
            .filter(|drawer| drawer.terminal.ran_before())
    }

    pub fn shown(&self) -> tabs::Tab {
        let drawer = self.shown_drawer();
        tabs::Tab {
            number: self.number,
            name: self.name(),
            place: self.texts.place.in_force().to_owned(),
            folder: self.plan.folder.clone(),
            agent: self.agent.terminal.number,
            drawer: drawer.map(|drawer| drawer.terminal.number),
            drawer_is_open: drawer.is_some_and(|drawer| drawer.is_open),
            last_report_was_seen: self
                .agent
                .final_report
                .as_ref()
                .is_some_and(FinalReport::was_seen),
        }
    }

    pub fn changes_its_texts(&mut self, change: impl FnOnce(&mut Texts)) -> Reaction {
        let texts_before = self.texts.clone();
        let shown_before = self.shown();
        change(&mut self.texts);
        Reaction {
            list_changed: self.shown() != shown_before,
            saving: (self.texts != texts_before).then_some(Saving::WithinASecond),
            ..Reaction::default()
        }
    }

    pub fn shown_terminals(&self) -> impl Iterator<Item = &Terminal> {
        [&self.agent.terminal]
            .into_iter()
            .chain(self.shown_drawer().map(|drawer| &drawer.terminal))
    }

    pub fn has_the_agent(&self, terminal: TerminalNumber) -> bool {
        self.agent.terminal.number == terminal
    }

    pub fn has_the_drawer(&self, terminal: TerminalNumber) -> bool {
        self.drawer
            .as_ref()
            .is_some_and(|drawer| drawer.terminal.number == terminal)
    }

    pub fn into_terminals(self) -> impl Iterator<Item = Terminal> {
        [self.agent.terminal]
            .into_iter()
            .chain(self.drawer.map(|drawer| drawer.terminal))
    }

    pub fn would_stop(&self, runs_a_command: impl Fn(TerminalNumber) -> bool) -> Option<WouldStop> {
        what_would_stop(
            self.agent.terminal.is_running() && is_work_that_closing_would_stop(self.agent.status),
            self.shown_drawer().is_some_and(|drawer| {
                drawer.terminal.is_running() && runs_a_command(drawer.terminal.number)
            }),
        )
    }

    pub fn begin_the_agent(&mut self, asker: Asker, room: Room) -> StartRequest {
        let next = self.plan.next_command(self.session.as_deref());
        self.agent.title.clear();
        self.agent.has_reported_its_session = false;
        self.agent.session_that_holds_nothing_yet = None;
        self.agent.terminal.starting = Some(Starting {
            askers: vec![asker],
            program: Some(next.command.program.clone()),
            session_to_use: next.session_to_use,
        });
        StartRequest {
            wanted: agent_wanted(next.command),
            ..shell_in(&self.plan.folder, self.agent.terminal.number, room)
        }
    }

    pub fn agent_runs(&mut self, now: Instant) -> Vec<Asker> {
        let start = self.agent.terminal.runs(now);
        if start.session_to_use.is_some() && start.session_to_use == self.session {
            self.session = None;
        }
        self.left_by_the_person = None;
        self.agent.status = None;
        self.agent.final_report = None;
        start.askers
    }

    pub fn is_left_by_the_person(&mut self, now: Instant) {
        self.left_by_the_person = Some(LeftByThePerson {
            session: self.session.take(),
            at: now,
        });
    }

    pub fn takes_the_session(&mut self, session: &str) -> bool {
        if let Some(left) = &mut self.left_by_the_person
            && self.agent.terminal.starting.is_none()
        {
            left.session = Some(session.to_owned());
            return false;
        }
        self.left_by_the_person = None;
        if let Some(starting) = &mut self.agent.terminal.starting {
            starting.session_to_use = None;
        }
        let changed = self.session.as_deref() != Some(session);
        self.session = Some(session.to_owned());
        self.agent.has_reported_its_session = true;
        self.agent.session_that_holds_nothing_yet = None;
        changed
    }

    pub fn begins_the_session(&mut self, session: &str) -> bool {
        if self.agent.has_reported_its_session && self.session.as_deref() == Some(session) {
            return false;
        }
        if let Some(left) = &mut self.left_by_the_person {
            left.session.take_if(|own| own != session);
        }
        self.agent.has_reported_its_session = true;
        self.agent.session_that_holds_nothing_yet = Some(session.to_owned());
        self.session.take().is_some()
    }

    pub fn has_the_session(&self, session: &str) -> bool {
        [&self.session, &self.agent.session_that_holds_nothing_yet]
            .into_iter()
            .any(|own| own.as_deref() == Some(session))
    }

    pub fn loses_the_session(&mut self, session: &str) -> bool {
        if let Some(left) = &mut self.left_by_the_person {
            left.session.take_if(|own| own == session);
        }
        self.agent
            .session_that_holds_nothing_yet
            .take_if(|own| own == session);
        self.session.take_if(|own| own == session).is_some()
    }

    pub fn counts_as_running_when_it_was_left_shortly_before(&mut self, now: Instant) -> bool {
        let session = self
            .left_by_the_person
            .take_if(|left| {
                now.saturating_duration_since(left.at) <= LONGEST_FROM_AN_END_TO_THAT_OF_THE_HOLDER
            })
            .and_then(|left| left.session);
        let has_a_session_again = session.is_some();
        self.session = self.session.take().or(session);
        has_a_session_again
    }

    pub fn drawer_ended(&mut self, end: End, now: Instant) {
        self.drawer = self.drawer.take().and_then(|mut drawer| {
            let stays = drawer.is_open && drawer.failed_at_the_start(end, now);
            drawer.terminal.life = Life::Ended(end);
            stays.then_some(drawer)
        });
    }
}
