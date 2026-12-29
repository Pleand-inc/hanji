use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs;
use hanji_protocol::terminal::State;

use super::looks::Looks;
use super::numbers::Numbers;
use super::tab::Tab;
use super::terminal::Terminal;

#[derive(Debug, Default)]
pub struct Tabs {
    pub(super) in_order: Vec<Tab>,
    pub(super) openings: Vec<Tab>,
    pub(super) quick_shell: Option<Terminal>,
    pub(super) looks: Looks,
    pub(super) numbers: Numbers,
    pub(super) holder_is_ending: bool,
}

impl Tabs {
    #[must_use]
    pub fn list(&self) -> Vec<tabs::Tab> {
        self.in_order.iter().map(Tab::shown).collect()
    }

    #[must_use]
    pub fn terminals(&self) -> Vec<(TerminalNumber, State)> {
        self.in_order
            .iter()
            .flat_map(Tab::shown_terminals)
            .map(|terminal| (terminal.number, terminal.state()))
            .collect()
    }

    #[must_use]
    pub fn state_of(&self, terminal: TerminalNumber) -> Option<State> {
        self.in_order
            .iter()
            .flat_map(Tab::shown_terminals)
            .chain(self.quick_shell_that_ran())
            .find(|known| known.number == terminal)
            .map(Terminal::state)
    }

    #[must_use]
    pub fn whose_agent_is_in(&self, terminal: TerminalNumber) -> Option<TabNumber> {
        self.in_order
            .iter()
            .chain(&self.openings)
            .find(|tab| tab.has_the_agent(terminal))
            .map(|tab| tab.number)
    }

    pub(super) fn tab(&self, number: TabNumber) -> Option<&Tab> {
        self.in_order.iter().find(|tab| tab.number == number)
    }

    pub(super) fn tab_mut(&mut self, number: TabNumber) -> Option<&mut Tab> {
        self.in_order.iter_mut().find(|tab| tab.number == number)
    }

    pub(super) fn tab_of_the_agent(&mut self, terminal: TerminalNumber) -> Option<&mut Tab> {
        self.in_order
            .iter_mut()
            .find(|tab| tab.has_the_agent(terminal))
    }

    pub(super) fn tab_of_the_drawer(&mut self, terminal: TerminalNumber) -> Option<&mut Tab> {
        self.in_order
            .iter_mut()
            .find(|tab| tab.has_the_drawer(terminal))
    }

    pub(super) fn all_with_the_openings(&mut self) -> impl Iterator<Item = &mut Tab> {
        self.in_order.iter_mut().chain(&mut self.openings)
    }
}
