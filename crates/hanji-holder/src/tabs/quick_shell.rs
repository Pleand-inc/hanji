use std::time::Instant;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::End;
use hanji_protocol::viewer::OpenQuickTerminal;

use super::commands::shell_in;
use super::reaction::{Act, Asker, Reaction, Sent};
use super::starts::StartFailure;
use super::table::Tabs;
use super::terminal::{Life, Starting, Terminal};

pub const FOLDER_OF_THE_QUICK_SHELL: &str = "~/";

impl Tabs {
    #[must_use]
    pub fn open_the_quick_shell(&mut self, sent: Sent<OpenQuickTerminal>) -> Reaction {
        let OpenQuickTerminal { request, room } = sent.message;
        let asker = Asker {
            by: sent.by,
            request,
        };
        let shell = self
            .quick_shell
            .get_or_insert_with(|| Terminal::new(self.numbers.next_terminal()));
        if shell.lets_wait_for_its_start(asker) {
            return Reaction::default();
        }
        if shell.is_running() {
            let outcome = Outcome::AcceptedWithTerminal(shell.number);
            return Reaction::default().answering(&[asker], &outcome);
        }
        shell.starting = Some(Starting {
            askers: vec![asker],
            ..Starting::default()
        });
        Reaction {
            acts: vec![Act::Start(shell_in(
                FOLDER_OF_THE_QUICK_SHELL,
                shell.number,
                room,
            ))],
            terminals_changed: shell
                .ran_before()
                .then_some(shell.number)
                .into_iter()
                .collect(),
            ..Reaction::default()
        }
    }

    #[must_use]
    pub fn quick_terminal(&self) -> Option<TerminalNumber> {
        self.quick_shell.as_ref().map(|shell| shell.number)
    }

    pub(super) fn quick_shell_in(&mut self, terminal: TerminalNumber) -> Option<&mut Terminal> {
        self.quick_shell
            .as_mut()
            .filter(|shell| shell.number == terminal)
    }

    pub(super) fn quick_shell_that_ran(&self) -> Option<&Terminal> {
        self.quick_shell.as_ref().filter(|shell| shell.ran_before())
    }

    pub(super) fn quick_shell_runs(
        &mut self,
        terminal: TerminalNumber,
        now: Instant,
    ) -> Option<Reaction> {
        let start = self.quick_shell_in(terminal)?.runs(now);
        let told = Reaction {
            terminals_changed: vec![terminal],
            ..Reaction::default()
        };
        Some(told.answering(&start.askers, &Outcome::AcceptedWithTerminal(terminal)))
    }

    pub(super) fn quick_shell_did_not_start(
        &mut self,
        terminal: TerminalNumber,
        failure: StartFailure,
    ) -> Option<(Vec<Asker>, Refusal)> {
        let start = self.quick_shell_in(terminal)?.starting.take()?;
        self.quick_shell.take_if(|shell| !shell.ran_before());
        let refusal = failure.refusal(FOLDER_OF_THE_QUICK_SHELL, &start);
        Some((start.askers, refusal))
    }

    pub(super) fn quick_shell_ended(
        &mut self,
        terminal: TerminalNumber,
        end: End,
    ) -> Option<Reaction> {
        self.quick_shell_in(terminal)?.life = Life::Ended(end);
        Some(Reaction {
            terminals_changed: vec![terminal],
            ..Reaction::default()
        })
    }
}
