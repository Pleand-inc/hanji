use hanji_configuration::options::{ResumeCommand, StartAgents};
use hanji_configuration::view::TerminalOfATab;
use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::{ChangeTabs, Opening, TabChange};
use hanji_protocol::viewer::{FromViewer, Start};

use crate::computer::KnownTerminal;
use crate::session::{Asked, Session};

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum FirstTab {
    InTheFolderOfTheOptions,
    In(String),
}

impl FirstTab {
    fn folder(self) -> Option<String> {
        match self {
            Self::InTheFolderOfTheOptions => None,
            Self::In(folder) => Some(folder),
        }
    }
}

impl Session {
    pub(super) fn keep_a_tab_shown(&mut self) {
        if !self.computer.has_told_its_tabs() {
            return;
        }
        let is_there = |tab: &TabNumber| self.computer.tab(*tab).is_some();
        let shown = self.shown.filter(is_there).or_else(|| {
            let neighbour = self.place_of_the_shown;
            neighbour
                .and_then(|place| self.computer.neighbour_of(place))
                .or_else(|| {
                    let last = self.last_tab.number().filter(is_there);
                    last.filter(|_| self.shows_this_computer())
                })
                .or_else(|| self.computer.neighbour_of(0))
        });
        match shown {
            Some(tab) => self.show_the_tab(tab),
            None => self.shown = None,
        }
        if self.shown.is_some() {
            self.why_no_tab_was_opened = None;
        }
        self.place_of_the_shown = shown.and_then(|tab| self.computer.place_of(tab));
        self.drop_what_lost_its_terminal();
    }

    fn drop_what_lost_its_terminal(&mut self) {
        let quick_terminal = self.quick_terminal();
        let is_shown = |terminal: TerminalNumber| {
            quick_terminal == Some(terminal)
                || [TerminalOfATab::Agent, TerminalOfATab::Drawer]
                    .into_iter()
                    .any(|which| {
                        self.shown
                            .and_then(|tab| self.computer.terminal_of(tab, which))
                            == Some(terminal)
                    })
        };
        if self
            .selection
            .is_some_and(|selected| !is_shown(selected.terminal))
        {
            self.selection = None;
        }
        self.drop_the_input_for_what_is_gone();
        let field_is_of_a_tab_that_is_gone = self
            .field
            .as_ref()
            .is_some_and(|field| self.computer.tab(field.tab).is_none());
        if field_is_of_a_tab_that_is_gone {
            self.close_the_field();
        }
    }

    pub(super) fn show_the_tab(&mut self, tab: TabNumber) {
        if self.shown == Some(tab) {
            return;
        }
        self.end_the_composition();
        self.close_the_field();
        self.shown = Some(tab);
        self.laid_out.follow(tab);
        if self.shows_this_computer()
            && let Err(cause) = self.last_tab.keep(tab)
        {
            eprintln!("hanji-app: the number of the shown tab was not kept: {cause}");
        }
    }

    pub(super) fn go_to_the_tab(&mut self, tab: TabNumber) {
        self.close_the_settings();
        self.show_the_tab(tab);
    }

    pub(super) fn show_the_new_tab(&mut self, tab: TabNumber) {
        self.tabs_with_the_keys_in_the_drawer.remove(&tab);
        self.go_to_the_tab(tab);
    }

    pub(super) fn show_the_tab_that_the_person_opened(&mut self, tab: TabNumber) {
        self.show_the_new_tab(tab);
        if self.shows_this_computer() {
            self.ask_no_more_for_the_folder();
        }
    }

    pub(super) fn give_the_keys_to(&mut self, which: TerminalOfATab) {
        let Some(tab) = self.shown.filter(|_| which != self.focus()) else {
            return;
        };
        self.end_the_composition();
        self.note_which_has_the_keys(tab, which);
    }

    pub(super) fn note_which_has_the_keys(&mut self, tab: TabNumber, which: TerminalOfATab) {
        match which {
            TerminalOfATab::Agent => {
                self.tabs_with_the_keys_in_the_drawer.remove(&tab);
            }
            TerminalOfATab::Drawer => {
                self.tabs_with_the_keys_in_the_drawer.insert(tab);
            }
        }
    }

    pub(super) fn start_what_is_due(&mut self) {
        if self.is_the_quick_terminal() {
            self.ask_for_the_quick_shell();
            return;
        }
        let agent = self.shown_agent_to_start();
        let starts_every_agent = self.left_to_begin.starts_every_agent;
        let opens_the_first_tab =
            self.left_to_begin.first_tab.is_some() && self.shows_this_computer();
        let is_nothing_due = !opens_the_first_tab && !starts_every_agent && agent.is_none();
        if is_nothing_due
            || self.has_to_ask_for_the_folder()
            || !self.link.is_attached()
            || !self.computer.has_told_its_tabs()
            || !self.has_a_configuration
            || self.room_for(TerminalOfATab::Agent, false).is_none()
        {
            return;
        }
        if opens_the_first_tab
            && let Some(first_tab) = self.left_to_begin.first_tab.take()
            && self.computer.tabs().is_empty()
        {
            self.open_a_tab(first_tab.folder(), true);
        }
        if starts_every_agent && self.knows_every_agent() {
            self.left_to_begin.starts_every_agent = false;
            let options = &self.configuration.runtime.layers().options;
            if options.start_agents == Some(StartAgents::AtOnce) {
                self.start_every_agent();
            }
        }
        if let Some(agent) = agent
            && self.agents_started_as_shown.insert(agent)
        {
            self.start(agent);
        }
    }

    pub(super) fn knows_every_agent(&self) -> bool {
        let mut tabs = self.computer.tabs().iter();
        tabs.all(|tab| self.computer.terminal(tab.agent).is_some())
    }

    fn start_every_agent(&mut self) {
        let agents: Vec<TerminalNumber> = self
            .computer
            .tabs()
            .iter()
            .map(|tab| tab.agent)
            .filter(|agent| self.was_never_started(*agent))
            .collect();
        for agent in agents {
            self.agents_started_as_shown.insert(agent);
            self.start(agent);
        }
    }

    fn was_never_started(&self, terminal: TerminalNumber) -> bool {
        self.computer
            .terminal(terminal)
            .is_some_and(KnownTerminal::was_never_started)
    }

    fn shown_agent_to_start(&self) -> Option<TerminalNumber> {
        let is_visible = self.app.window().is_some_and(|window| window.is_visible);
        self.shown
            .filter(|_| is_visible)
            .and_then(|tab| self.computer.terminal_of(tab, TerminalOfATab::Agent))
            .filter(|agent| {
                self.was_never_started(*agent) && !self.agents_started_as_shown.contains(agent)
            })
    }

    fn tab_and_kind_of(&self, terminal: TerminalNumber) -> Option<(TabNumber, TerminalOfATab)> {
        self.computer.tabs().iter().find_map(|tab| {
            if tab.agent == terminal {
                Some((tab.number, TerminalOfATab::Agent))
            } else {
                (tab.drawer == Some(terminal)).then_some((tab.number, TerminalOfATab::Drawer))
            }
        })
    }

    pub(super) fn start(&mut self, terminal: TerminalNumber) {
        if self.is_the_quick_terminal() {
            self.forget_the_quick_shell();
            return;
        }
        let room = self.tab_and_kind_of(terminal).and_then(|(tab, which)| {
            let is_open = self.computer.tab(tab)?.drawer_is_open;
            self.room_for(which, is_open)
        });
        let Some(room) = room else {
            return;
        };
        if let Some(known) = self.computer.terminal_mut(terminal) {
            known.note_that_it_is_started();
        }
        let request = self.link.next_request();
        self.asked.insert(request, Asked::ToStart(terminal));
        self.link.send(FromViewer::Start(Start {
            request,
            terminal,
            room,
        }));
    }

    pub(super) fn open_a_tab(&mut self, folder: Option<String>, only_when_there_is_none: bool) {
        let options = &self.configuration.runtime.layers().options;
        let (Some(folder), Some(start)) = (
            folder.or_else(|| options.new_tab_folder.clone()),
            options.new_tab_command.clone(),
        ) else {
            eprintln!("hanji-app: the configuration names no folder and command of a new tab");
            return;
        };
        let resume = options
            .new_tab_resume_command
            .as_ref()
            .and_then(ResumeCommand::command);
        let Some(room) = self.room_for(TerminalOfATab::Agent, false) else {
            return;
        };
        let change = TabChange::Open(Opening {
            folder: folder.clone(),
            start,
            resume,
            room,
            only_when_there_is_none,
        });
        let asked = if only_when_there_is_none {
            Asked::ForTheFirstTab(folder)
        } else {
            Asked::ForANewTab(folder)
        };
        self.ask_for_a_change(change, asked);
    }

    pub(super) fn ask_for_a_change(&mut self, change: TabChange, asked: Asked) {
        if !self.link.takes_input() {
            return;
        }
        let request = self.link.next_request();
        self.asked.insert(request, asked);
        self.link
            .send(FromViewer::ChangeTabs(ChangeTabs { request, change }));
    }
}
