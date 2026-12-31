use std::path::PathBuf;

use hanji_protocol::answer::{
    Answer, InputRefusal, InputRefused, Outcome, Refusal, SizeRefusal, SizeRefused,
};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{RequestNumber, TerminalNumber};
use hanji_protocol::viewer::{
    Colours, FromViewer, Input, InputSource, NewRoom, ReadHistory, StartReport, StartResult, Taken,
};

use super::engine::Engine;
use super::holder::Holder;
use super::limits::{MOST_ROWS_OF_A_READING, a_terminal_takes};
use super::translating::colors_of;
use crate::log::Event;
use crate::programs::{self, Reason, Report};
use crate::tabs::{ConnectionNumber, Sent};

fn outcome_told_by(result: StartResult) -> programs::Outcome {
    match result {
        StartResult::Runs => programs::Outcome::Runs,
        StartResult::FolderMissing => programs::Outcome::Fails(Reason::FolderMissing),
        StartResult::CommandMissing => programs::Outcome::Fails(Reason::CommandMissing),
        StartResult::ShellNotStarted => programs::Outcome::Fails(Reason::ShellNotStarted),
    }
}

impl<E: Engine> Holder<E> {
    pub(super) fn take_a_message(&mut self, message: FromViewer, by: ConnectionNumber) {
        match message {
            FromViewer::ChangeTabs(message) => {
                let programs = &self.programs;
                let asked = (Sent { by, message }, self.home.as_path());
                let reaction = self.tabs.change(asked, |terminal| {
                    programs.works_in_the_foreground(programs::TerminalNumber(terminal.0))
                });
                self.react(reaction);
            }
            FromViewer::Start(message) => {
                if self.an_agent_outlived_a_kill_in(message.terminal) {
                    self.refuse((by, message.request), Refusal::AlreadyRunning);
                    return;
                }
                let reaction = self.tabs.start(Sent { by, message });
                self.react(reaction);
            }
            FromViewer::Looking(message) => {
                let reaction = self.tabs.looking(Sent { by, message }, self.now);
                self.react(reaction);
            }
            FromViewer::Session(message) => {
                let reaction = self.tabs.session_is(Sent { by, message }, &self.home);
                self.react(reaction);
            }
            FromViewer::Tell(message) => {
                let reaction = self.tabs.texts_are_told(Sent { by, message });
                self.react(reaction);
            }
            FromViewer::SendText(message) => self.take_a_text_from_outside(&message, by),
            FromViewer::Show(message) => self.show(message, by),
            FromViewer::Size(message) => self.take_a_room(message, by),
            FromViewer::Input(message) => self.take_input(message, by),
            FromViewer::Taken(message) => self.take_what_was_taken(message, by),
            FromViewer::ReadHistory(message) => self.take_a_reading(message, by),
            FromViewer::Colours(message) => self.take_colours(message),
            FromViewer::OpenQuickTerminal(message) => self.open_the_quick_terminal(message, by),
            FromViewer::StartReport(message) => self.take_a_start_report(&message, by),
        }
    }

    fn an_agent_outlived_a_kill_in(&self, terminal: TerminalNumber) -> bool {
        self.tabs
            .whose_agent_is_in(terminal)
            .is_some_and(|tab| self.processes.an_agent_outlived_a_kill_in(tab))
    }

    pub(super) fn answer(&mut self, asker: (ConnectionNumber, RequestNumber), outcome: Outcome) {
        let (to, request) = asker;
        if let Some(connection) = self.connections.get_mut(&to) {
            connection.pending.answer(Answer { request, outcome });
        }
    }

    pub(super) fn refuse(&mut self, asker: (ConnectionNumber, RequestNumber), refusal: Refusal) {
        self.answer(asker, Outcome::Refused(refusal));
    }

    fn take_a_room(&mut self, message: NewRoom, by: ConnectionNumber) {
        let NewRoom { terminal, room } = message;
        let Some(shown) = self
            .connections
            .get_mut(&by)
            .and_then(|connection| connection.shown(terminal))
        else {
            return;
        };
        if !a_terminal_takes(room.size.columns, room.size.rows) {
            self.size_was_refused(terminal, by);
            return;
        }
        shown.room = room;
        self.decide_the_size_of(terminal);
    }

    pub(super) fn size_was_refused(&mut self, terminal: TerminalNumber, by: ConnectionNumber) {
        self.log.write(Event::RequestFailed {
            result: "size-refused",
            error: None,
        });
        if let Some(connection) = self.connections.get_mut(&by) {
            connection
                .pending
                .refusal(FromHolder::SizeRefused(SizeRefused {
                    terminal,
                    refusal: SizeRefusal::SizeRefused,
                }));
        }
    }

    fn take_input(&mut self, message: Input, by: ConnectionNumber) {
        let Input {
            terminal,
            source,
            known_refusals_with_input_full: known,
            bytes,
        } = message;
        if source == InputSource::Typed {
            self.was_typed_at_by(terminal, by);
        }
        let given = self
            .connections
            .get(&by)
            .and_then(|connection| connection.refusals_with_input_full.get(&terminal))
            .copied()
            .unwrap_or_default();
        let refusal = if self.is_hidden_from(by, terminal) {
            InputRefusal::NotRunning
        } else if known < given {
            InputRefusal::InputFull
        } else {
            match self.give_to_the_program_in(terminal, &bytes) {
                Ok(()) => return,
                Err(refusal) => refusal,
            }
        };
        let Some(connection) = self.connections.get_mut(&by) else {
            return;
        };
        if refusal == InputRefusal::InputFull {
            *connection
                .refusals_with_input_full
                .entry(terminal)
                .or_default() += 1;
        }
        connection
            .pending
            .refusal(FromHolder::InputRefused(InputRefused { terminal, refusal }));
    }

    pub(super) fn give_to_the_program_in(
        &mut self,
        terminal: TerminalNumber,
        bytes: &[u8],
    ) -> Result<(), InputRefusal> {
        self.programs
            .input(programs::TerminalNumber(terminal.0), bytes)
            .map_err(|refusal| match refusal {
                programs::InputRefusal::NotRunning => InputRefusal::NotRunning,
                programs::InputRefusal::Full => {
                    self.log.write(Event::LimitReached {
                        limit: "input-full",
                    });
                    InputRefusal::InputFull
                }
            })
    }

    fn was_typed_at_by(&mut self, terminal: TerminalNumber, by: ConnectionNumber) {
        let moment = self.next_moment();
        let Some(shown) = self
            .connections
            .get_mut(&by)
            .and_then(|connection| connection.shown(terminal))
        else {
            return;
        };
        shown.claim.typed_at = Some(moment);
        self.decide_the_size_of(terminal);
    }

    fn take_what_was_taken(&mut self, message: Taken, by: ConnectionNumber) {
        if let Some(shown) = self
            .connections
            .get_mut(&by)
            .and_then(|connection| connection.shown(message.terminal))
        {
            shown.is_taken_up_to(message.sequence);
        }
    }

    fn take_a_reading(&mut self, message: ReadHistory, by: ConnectionNumber) {
        let asker = (by, message.request);
        if !self.is_known_to(by, message.terminal) {
            self.refuse(asker, Refusal::TerminalUnknown);
        } else if !(1..=MOST_ROWS_OF_A_READING).contains(&message.count) {
            self.refuse(asker, Refusal::CountRefused);
        } else if let Some(connection) = self.connections.get_mut(&by) {
            connection.pending.reading(message);
        }
    }

    fn take_colours(&mut self, message: Colours) {
        for terminal in self.terminals.set_the_colors(colors_of(message)) {
            self.engine_failed(terminal);
        }
    }

    fn take_a_start_report(&mut self, message: &StartReport, by: ConnectionNumber) {
        let asker = (by, message.request);
        let happened = self.programs.told(&Report {
            socket: PathBuf::new(),
            secret: message.secret.text().to_owned(),
            outcome: outcome_told_by(message.result),
        });
        match happened {
            Some(happened) => {
                self.take_what_happened(&happened);
                self.answer(asker, Outcome::Accepted);
            }
            None => self.refuse(asker, Refusal::TerminalUnknown),
        }
    }
}
