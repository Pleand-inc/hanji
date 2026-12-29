use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::viewer::OpenQuickTerminal;

use super::connection::Connection;
use super::engine::Engine;
use super::holder::Holder;
use super::pending::MadeBy;
use crate::programs;
use crate::tabs::{ConnectionNumber, Sent};

impl<E: Engine> Holder<E> {
    pub(super) fn open_the_quick_terminal(
        &mut self,
        message: OpenQuickTerminal,
        by: ConnectionNumber,
    ) {
        let Some(connection) = self.connections.get_mut(&by) else {
            return;
        };
        if !connection.asked_for_the_quick_terminal {
            connection.asked_for_the_quick_terminal = true;
            if let Some(terminal) = self.tabs.quick_terminal() {
                connection.pending.terminal(terminal, MadeBy::TheHolder);
            }
        }
        let reaction = self.tabs.open_the_quick_shell(Sent { by, message });
        let is_a_start = !reaction.acts.is_empty();
        self.react(reaction);
        if let Some(terminal) = self.tabs.quick_terminal().filter(|_| is_a_start) {
            for connection in self.viewers_told_of(terminal) {
                connection.pending.start(terminal);
            }
        }
    }

    pub(super) fn viewers_told_of(
        &mut self,
        terminal: TerminalNumber,
    ) -> impl Iterator<Item = &mut Connection> {
        let is_the_quick_one = self.tabs.quick_terminal() == Some(terminal);
        self.connections.values_mut().filter(move |connection| {
            connection.is_attached()
                && (connection.asked_for_the_quick_terminal || !is_the_quick_one)
        })
    }

    pub(super) fn is_hidden_from(&self, by: ConnectionNumber, terminal: TerminalNumber) -> bool {
        self.tabs.quick_terminal() == Some(terminal)
            && self
                .connections
                .get(&by)
                .is_none_or(|connection| !connection.asked_for_the_quick_terminal)
    }

    pub(super) fn is_known_to(&self, by: ConnectionNumber, terminal: TerminalNumber) -> bool {
        self.tabs.state_of(terminal).is_some() && !self.is_hidden_from(by, terminal)
    }

    pub(super) fn keep_the_quick_shell_out_of_the_records(&mut self) {
        let process = self.tabs.quick_terminal().and_then(|terminal| {
            self.programs
                .process_of(programs::TerminalNumber(terminal.0))
        });
        if let Some(process) = process {
            self.processes.stays_out_of_the_records(process);
        }
    }
}
